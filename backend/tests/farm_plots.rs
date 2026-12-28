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

fn plot(hill_id: &Value, name: &str) -> Value {
    json!({
        "hillId": hill_id, "name": name, "areaHa": "1.25",
        "treeCount": 180, "plantingYear": 2024, "isActive": true,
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
async fn hills_and_plots_can_be_added_edited_and_removed(db: PgPool) {
    let (app, admin) = setup(db).await;

    // Đồi mới, trùng tên thì báo
    let body = json!({ "name": "Đồi Bắc", "areaHa": "2.5" });
    let hill = send(&app, &admin, Method::POST, HILLS, body.clone()).await;
    assert_eq!(hill.status, StatusCode::CREATED, "{}", hill.body);
    let duplicate = send(&app, &admin, Method::POST, HILLS, body).await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    let hill_uri = format!("{HILLS}/{}", hill.body["id"].as_str().unwrap());

    // Thêm lô, sửa lô
    let created = send(
        &app,
        &admin,
        Method::POST,
        PLOTS,
        plot(&hill.body["id"], "Lô A"),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["areaHa"], "1.250");
    let plot_uri = format!("{PLOTS}/{}", created.body["id"].as_str().unwrap());
    let mut hidden = plot(&hill.body["id"], "Lô B");
    hidden["isActive"] = json!(false);
    let updated = send(&app, &admin, Method::PUT, &plot_uri, hidden).await;
    assert_eq!(updated.body["name"], "Lô B");
    assert_eq!(updated.body["isActive"], false);

    // Đồi còn lô thì không xóa được, hết lô mới xóa được
    let blocked = send(&app, &admin, Method::DELETE, &hill_uri, Value::Null).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    for uri in [plot_uri, hill_uri] {
        let removed = send(&app, &admin, Method::DELETE, &uri, Value::Null).await;
        assert_eq!(removed.status, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test]
async fn plot_with_data_can_only_be_hidden(db: PgPool) {
    let (app, admin) = setup(db).await;
    let plot_id = app.get(PLOTS, &admin).await.body[0]["plots"][0]["id"].clone();
    let order = json!({
        "workers": [{
            "requestId": "0b7f3c1e-58f5-4d0c-9a51-0f7f0d3f1a01",
            "workerName": "Tuấn",
        }],
        "taskName": "Cắt cỏ", "taskKind": "mowing", "plotId": plot_id,
        "startDate": "2026-12-14", "endDate": "2026-12-14",
    });
    let labor = admin.on("labor.attendance");
    let created = send(&app, &labor, Method::POST, "/api/labor/attendance", order).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);

    let uri = format!("{PLOTS}/{}", plot_id.as_str().unwrap());
    let removed = send(&app, &admin, Method::DELETE, &uri, Value::Null).await;

    assert_eq!(removed.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn invalid_input_and_missing_rights_are_rejected(db: PgPool) {
    let (app, admin) = setup(db).await;
    let hill_id = app.get(PLOTS, &admin).await.body[0]["id"].clone();
    for (field, value) in [
        ("name", json!(" ")),
        ("areaHa", json!("0")),
        ("areaHa", json!("1.2345")),
        ("treeCount", json!(-1)),
        ("plantingYear", json!(24)),
        ("hillId", json!("0b7f3c1e-58f5-4d0c-9a51-0f7f0d3f1aff")),
    ] {
        let mut body = plot(&hill_id, "Lô mới");
        body[field] = value;
        let response = send(&app, &admin, Method::POST, PLOTS, body).await;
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
    let denied = send(&app, &staff, Method::POST, PLOTS, plot(&hill_id, "X")).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}
