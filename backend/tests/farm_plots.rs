mod common;

use axum::http::{Method, StatusCode};
use chrono::{Datelike, Months, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const PLOTS: &str = "/api/farm/plots";
const HILLS: &str = "/api/farm/plots/hills";

async fn setup(db: PgPool) -> (TestApp, Caller) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("farm.plots");
    (app, admin)
}

async fn send(
    app: &TestApp,
    caller: &Caller,
    method: Method,
    uri: &str,
    body: Value,
) -> TestResponse {
    app.send(method, uri, Some(caller), Some(body)).await
}

fn hill(name: &str) -> Value {
    json!({
        "name": name, "areaHa": "2.5", "treeCount": 180, "plantingYear": 2024, "isActive": true,
    })
}

#[sqlx::test]
async fn starts_with_five_hills_of_one_plot(db: PgPool) {
    let (app, admin) = setup(db).await;

    let hills = app.get(PLOTS, &admin).await.body;

    let hills = hills.as_array().unwrap();
    assert_eq!(hills.len(), 5);
    assert!(
        hills
            .iter()
            .all(|hill| hill["plots"].as_array().unwrap().len() == 1)
    );
}

#[sqlx::test]
async fn hill_can_be_added_edited_and_removed(db: PgPool) {
    let (app, admin) = setup(db).await;

    // Đồi mới có sẵn một lô ngầm để giao việc. Trùng tên thì báo
    let created = send(&app, &admin, Method::POST, HILLS, hill("Đồi Bắc")).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["areaHa"], "2.500");
    assert_eq!(created.body["plots"].as_array().unwrap().len(), 1);
    assert_eq!(created.body["plots"][0]["treeCount"], 180);
    let duplicate = send(&app, &admin, Method::POST, HILLS, hill("Đồi Bắc")).await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    let options = app
        .get(
            "/api/labor/attendance/options",
            &admin.on("labor.attendance"),
        )
        .await;
    let names = options.body["plots"].as_array().unwrap();
    assert!(names.iter().any(|plot| plot["hillName"] == "Đồi Bắc"));

    // Sửa: vẫn là lô cũ
    let uri = format!("{HILLS}/{}", created.body["id"].as_str().unwrap());
    let mut resting = hill("Đồi Nam");
    resting["isActive"] = json!(false);
    resting["treeCount"] = Value::Null;
    let updated = send(&app, &admin, Method::PUT, &uri, resting).await;
    assert_eq!(updated.body["name"], "Đồi Nam");
    assert_eq!(
        updated.body["plots"][0]["id"],
        created.body["plots"][0]["id"]
    );
    assert_eq!(updated.body["plots"][0]["isActive"], false);
    assert_eq!(updated.body["plots"][0]["treeCount"], Value::Null);

    // Chưa có dữ liệu thì xóa được
    let removed = send(&app, &admin, Method::DELETE, &uri, Value::Null).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let missing = send(&app, &admin, Method::DELETE, &uri, Value::Null).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn planting_month_gives_the_tree_age(db: PgPool) {
    let (app, admin) = setup(db).await;
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    let planted = today.checked_sub_months(Months::new(30)).unwrap();
    let mut input = hill("Đồi Bắc");
    input["plantingYear"] = json!(planted.year());

    // Chỉ có năm thì chưa đủ để tính tuổi
    let created = send(&app, &admin, Method::POST, HILLS, input.clone()).await;
    assert_eq!(created.body["plots"][0]["age"], Value::Null);

    input["plantingMonth"] = json!(planted.month());
    let uri = format!("{HILLS}/{}", created.body["id"].as_str().unwrap());
    let updated = send(&app, &admin, Method::PUT, &uri, input.clone()).await;
    let age = json!({ "yearNumber": 3, "years": 2, "months": 6 });
    assert_eq!(updated.body["plots"][0]["age"], age);

    // Thiếu năm, hoặc trồng ở tương lai
    let next = today.checked_add_months(Months::new(1)).unwrap();
    for (year, month) in [
        (Value::Null, planted.month()),
        (json!(next.year()), next.month()),
    ] {
        input["plantingYear"] = year;
        input["plantingMonth"] = json!(month);
        let rejected = send(&app, &admin, Method::PUT, &uri, input.clone()).await;
        assert_eq!(rejected.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test]
async fn hill_with_data_can_only_be_hidden(db: PgPool) {
    let (app, admin) = setup(db).await;
    let used = app.get(PLOTS, &admin).await.body[0].clone();
    let order = json!({
        "workers": [{
            "requestId": "0b7f3c1e-58f5-4d0c-9a51-0f7f0d3f1a01",
            "workerName": "Tuấn",
        }],
        "taskName": "Cắt cỏ", "taskKind": "mowing", "plotId": used["plots"][0]["id"],
        "startDate": "2026-12-14", "endDate": "2026-12-14",
    });
    let labor = admin.on("labor.attendance");
    let created = send(&app, &labor, Method::POST, "/api/labor/attendance", order).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);

    let uri = format!("{HILLS}/{}", used["id"].as_str().unwrap());
    let removed = send(&app, &admin, Method::DELETE, &uri, Value::Null).await;

    assert_eq!(removed.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn invalid_input_and_missing_rights_are_rejected(db: PgPool) {
    let (app, admin) = setup(db).await;
    for (field, value) in [
        ("name", json!(" ")),
        ("areaHa", json!("0")),
        ("areaHa", json!("1.2345")),
        ("treeCount", json!(-1)),
        ("plantingYear", json!(24)),
        ("plantingMonth", json!(0)),
        ("plantingMonth", json!(13)),
    ] {
        let mut body = hill("Đồi mới");
        body[field] = value;
        let response = send(&app, &admin, Method::POST, HILLS, body).await;
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{field}: {}",
            response.body
        );
    }

    let staff_id = app.create_user(&admin, "0911111111").await;
    let view = json!({ "farm.plots": rights(true, false, false, false) });
    app.create_group(&admin, "Chỉ xem", &[&staff_id], view)
        .await;
    let staff = app.caller("0911111111").await.on("farm.plots");
    assert_eq!(app.get(PLOTS, &staff).await.status, StatusCode::OK);
    let denied = send(&app, &staff, Method::POST, HILLS, hill("X")).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn tree_book_keeps_the_living_count(db: PgPool) {
    let (app, admin) = setup(db).await;
    let created = send(&app, &admin, Method::POST, HILLS, hill("Đồi Bắc")).await;
    let plot = created.body["plots"][0]["id"].as_str().unwrap().to_owned();
    let book_uri = format!("{PLOTS}/{plot}/trees");
    let changes = format!("{PLOTS}/tree-changes");
    let change = |kind: &str, quantity: i32| {
        json!({
            "requestId": uuid::Uuid::from_u128(quantity.unsigned_abs().into()), "plotId": plot, "kind": kind,
            "quantity": quantity, "changedOn": "2026-12-01", "note": "Úng nước",
        })
    };

    // Chết 5 thì bớt 5, gửi lại cùng mã thì không bớt thêm
    let dead = change("dead", 5);
    for _ in 0..2 {
        let response = send(&app, &admin, Method::POST, &changes, dead.clone()).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    }
    send(&app, &admin, Method::POST, &changes, change("replanted", 3)).await;
    let book = app.get(&book_uri, &admin).await.body;
    assert_eq!(book["hillName"], "Đồi Bắc");
    assert_eq!(book["treeCount"], 178);
    assert_eq!(book["deadTotal"], 5);
    assert_eq!(book["replantedTotal"], 3);
    assert_eq!(book["changes"].as_array().unwrap().len(), 2);

    // Chết nhiều hơn số cây đang sống, ngày sau hôm nay, số 0 thì không ghi
    let mut tomorrow = change("dead", 1);
    tomorrow["changedOn"] = json!("2999-01-01");
    for wrong in [change("dead", 179), tomorrow, change("dead", 0)] {
        let response = send(&app, &admin, Method::POST, &changes, wrong).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Xóa dòng ghi sai thì số cây trở lại
    let dead_id = book["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|change| change["kind"] == "dead")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let uri = format!("{changes}/{dead_id}");
    let removed = app.send(Method::DELETE, &uri, Some(&admin), None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let book = app.get(&book_uri, &admin).await.body;
    assert_eq!(book["treeCount"], 183);
    let again = app.send(Method::DELETE, &uri, Some(&admin), None).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);

    // Đồi có sổ cây thì không xóa được
    let hill = format!("{HILLS}/{}", created.body["id"].as_str().unwrap());
    let kept = app.send(Method::DELETE, &hill, Some(&admin), None).await;
    assert_eq!(kept.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn dead_trees_stay_missing_until_replanted(db: PgPool) {
    let (app, admin) = setup(db).await;
    let created = send(&app, &admin, Method::POST, HILLS, hill("Đồi Bắc")).await;
    let plot = created.body["plots"][0]["id"].as_str().unwrap().to_owned();
    let changes = format!("{PLOTS}/tree-changes");
    let book_uri = format!("{PLOTS}/{plot}/trees");
    let change = |number: u8, kind: &str, quantity: i32, dead: &Value| {
        json!({
            "requestId": test_id(number), "plotId": plot, "kind": kind, "quantity": quantity,
            "changedOn": "2026-12-05", "deadChangeId": dead,
        })
    };

    // Cây chết: ghi chỗ và ảnh
    let mut dead = change(1, "dead", 3, &Value::Null);
    dead["place"] = json!(" Hàng 3 cây 12 ");
    dead["photo"] = json!({ "photo": "/9j/", "thumbnail": "/9j/" });
    let response = send(&app, &admin, Method::POST, &changes, dead).await;
    assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    let book = app.get(&book_uri, &admin).await.body;
    assert_eq!(book["missingTotal"], 3);
    assert_eq!(book["missing"][0]["place"], "Hàng 3 cây 12");
    assert_eq!(book["missing"][0]["hasPhoto"], true);
    let dead_id = book["missing"][0]["id"].clone();
    let dead_uri = format!("{changes}/{}", dead_id.as_str().unwrap());
    let photo = app.get(&format!("{dead_uri}/photo"), &admin).await;
    assert_eq!(photo.status, StatusCode::OK);

    // Dặm quá số thiếu, trước ngày chết, sai loại, sai đồi thì không ghi
    let mut early = change(3, "replanted", 1, &dead_id);
    early["changedOn"] = json!("2026-12-04");
    let mut other_hill = change(4, "replanted", 1, &dead_id);
    let hills = app.get(PLOTS, &admin).await.body;
    let other = hills
        .as_array()
        .unwrap()
        .iter()
        .find(|hill| hill["name"] == "Đồi 1")
        .unwrap();
    let mut counted = hill("Đồi 1");
    counted["treeCount"] = json!(10);
    let uri = format!("{HILLS}/{}", other["id"].as_str().unwrap());
    send(&app, &admin, Method::PUT, &uri, counted).await;
    other_hill["plotId"] = other["plots"][0]["id"].clone();
    let too_many = change(2, "replanted", 4, &dead_id);
    for wrong in [too_many, early, other_hill, change(5, "dead", 1, &dead_id)] {
        let response = send(&app, &admin, Method::POST, &changes, wrong).await;
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            response.body
        );
    }

    // Dặm một phần rồi dặm đủ, gửi lại do mất sóng vẫn không sao. Trồng thêm chỗ khác không tính
    send(
        &app,
        &admin,
        Method::POST,
        &changes,
        change(6, "replanted", 2, &dead_id),
    )
    .await;
    send(
        &app,
        &admin,
        Method::POST,
        &changes,
        change(7, "replanted", 9, &Value::Null),
    )
    .await;
    let hills = app.get(PLOTS, &admin).await.body;
    let missing = |hills: &Value| {
        let hills = hills.as_array().unwrap().iter();
        hills
            .map(|hill| hill["missingTotal"].as_i64().unwrap())
            .sum::<i64>()
    };
    assert_eq!(missing(&hills), 1);
    for _ in 0..2 {
        let last = change(8, "replanted", 1, &dead_id);
        let response = send(&app, &admin, Method::POST, &changes, last).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    }
    let book = app.get(&book_uri, &admin).await.body;
    assert_eq!(book["missingTotal"], 0);
    assert_eq!(book["missing"], json!([]));
    assert_eq!(book["treeCount"], 189);
    let replanted = &book["changes"][0];
    assert_eq!(replanted["place"], "Hàng 3 cây 12");

    // Đã dặm thì phải xóa dòng dặm trước, xóa rồi thì chỗ đó lại thiếu
    let kept = app
        .send(Method::DELETE, &dead_uri, Some(&admin), None)
        .await;
    assert_eq!(kept.status, StatusCode::CONFLICT);
    let uri = format!("{changes}/{}", replanted["id"].as_str().unwrap());
    app.send(Method::DELETE, &uri, Some(&admin), None).await;
    assert_eq!(app.get(&book_uri, &admin).await.body["missingTotal"], 1);
}

#[sqlx::test]
async fn tree_book_needs_a_tree_count_first(db: PgPool) {
    let (app, admin) = setup(db).await;
    let mut unknown = hill("Đồi Bắc");
    unknown["treeCount"] = Value::Null;
    let created = send(&app, &admin, Method::POST, HILLS, unknown).await;
    let body = json!({
        "requestId": "0b7f3c1e-58f5-4d0c-9a51-0f7f0d3f1a09", "plotId": created.body["plots"][0]["id"],
        "kind": "dead", "quantity": 1, "changedOn": "2026-12-01",
    });
    let uri = format!("{PLOTS}/tree-changes");
    let response = send(&app, &admin, Method::POST, &uri, body).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn hills_show_the_latest_log(db: PgPool) {
    let (app, admin) = setup(db).await;
    // Đồi 1 phun thuốc hôm kia, đã hủy dòng tưới hôm qua. Bón phân cho tất cả các đồi 5 ngày trước
    sqlx::query(
        "INSERT INTO farm_logs (request_id, kind, plot_id, done_on, quarantine_days, note,
                                created_by, cancelled_by, cancelled_at)
         SELECT gen_random_uuid(), v.kind,
                CASE WHEN v.is_hill_1 THEN
                    (SELECT p.id FROM plots p JOIN hills h ON h.id = p.hill_id WHERE h.name = 'Đồi 1')
                END,
                CURRENT_DATE - v.ago, NULL, v.note, u.id,
                CASE WHEN v.gone THEN u.id END, CASE WHEN v.gone THEN now() END
         FROM (VALUES ('spraying', TRUE, 2, 'Xịt ngừa nấm', FALSE), ('watering', TRUE, 1, '', TRUE),
                      ('fertilizing', FALSE, 5, '', FALSE)) v(kind, is_hill_1, ago, note, gone),
              (SELECT id FROM users LIMIT 1) u",
    )
    .execute(&app.db)
    .await
    .unwrap();

    let hills = app.get(PLOTS, &admin).await.body;
    assert_eq!(hills[0]["lastLog"]["kind"], "spraying");
    assert_eq!(hills[0]["lastLog"]["note"], "Xịt ngừa nấm");
    assert_eq!(hills[1]["lastLog"]["kind"], "fertilizing");
    // Đồi 5 chưa canh tác nên việc của tất cả các đồi không tính
    assert_eq!(hills[4]["lastLog"], Value::Null);

    // Không được xem Nhật ký canh tác thì không gửi
    let user_id = app.create_user(&admin, "0911111111").await;
    let permissions = json!({ "farm.plots": rights(true, false, false, false) });
    app.create_group(&admin, "Xem đồi", &[&user_id], permissions)
        .await;
    let viewer = app.caller("0911111111").await.on("farm.plots");
    let hills = app.get(PLOTS, &viewer).await.body;
    assert_eq!(hills[0]["lastLog"], Value::Null);
}
