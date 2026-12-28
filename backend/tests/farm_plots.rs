mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights};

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
