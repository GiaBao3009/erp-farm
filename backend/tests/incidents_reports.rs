mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const REPORTS: &str = "/api/incidents/reports";
const JPEG: &str = "/9j/";

struct Reports {
    app: TestApp,
    admin: Caller,
}

impl Reports {
    async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let admin = app.admin().await.on("incidents.reports");
        Self { app, admin }
    }

    async fn send(&self, method: Method, path: &str, body: Value) -> TestResponse {
        let uri = format!("{REPORTS}{path}");
        self.app
            .send(method, &uri, Some(&self.admin), Some(body))
            .await
    }

    async fn list(&self, query: &str) -> Vec<Value> {
        let uri = format!("{REPORTS}{query}");
        let body = self.app.get(&uri, &self.admin).await.body;
        body["items"].as_array().unwrap().clone()
    }

    async fn report(&self, request: u8, description: &str, photo: Value) {
        let body = json!({
            "requestId": test_id(request), "description": description, "plotId": null,
            "photo": photo,
        });
        let created = self.send(Method::POST, "", body).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }
}

#[sqlx::test]
async fn incident_is_reported_once_and_resolved(db: PgPool) {
    let reports = Reports::new(db).await;
    let photo = json!({ "photo": JPEG, "thumbnail": JPEG });
    reports.report(1, " Vỡ ống tưới ", photo).await;
    reports.report(1, "Vỡ ống tưới", Value::Null).await; // mất sóng gửi lại
    reports.report(2, "Máy bơm kêu to", Value::Null).await;
    let items = reports.list("").await;
    assert_eq!(items.len(), 2);
    assert_eq!(items[1]["description"], "Vỡ ống tưới");
    assert_eq!(items[1]["thumbnail"], JPEG);
    assert_eq!(items[0]["thumbnail"], Value::Null);

    // Xử lý xong thì xuống dưới, bấm hai lần vẫn giữ ghi chú cũ
    let id = items[0]["id"].as_str().unwrap().to_string();
    let path = format!("/{id}/resolution");
    for note in ["Thay bạc đạn", "khác"] {
        let body = json!({ "isResolved": true, "note": note });
        let resolved = reports.send(Method::PUT, &path, body).await;
        assert_eq!(resolved.status, StatusCode::NO_CONTENT);
    }
    let items = reports.list("").await;
    assert_eq!(items[1]["id"], id);
    assert_eq!(items[1]["resolutionNote"], "Thay bạc đạn");
    assert_eq!(reports.list("?isResolved=false").await.len(), 1);

    // Mở lại, rồi xóa
    let body = json!({ "isResolved": false });
    reports.send(Method::PUT, &path, body).await;
    assert_eq!(reports.list("?isResolved=true").await.len(), 0);
    let removed = reports
        .send(Method::DELETE, &format!("/{id}"), Value::Null)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert_eq!(
        reports.app.audit_actions("incidents").await,
        ["create", "create", "update", "update", "delete"]
    );
}

#[sqlx::test]
async fn wrong_input_and_missing_rights_are_refused(db: PgPool) {
    let reports = Reports::new(db).await;
    for (description, photo) in [
        ("  ", Value::Null),
        ("Hỏng", json!({ "photo": "abc", "thumbnail": JPEG })),
    ] {
        let body = json!({ "requestId": test_id(1), "description": description, "photo": photo });
        let refused = reports.send(Method::POST, "", body).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Người chỉ được báo thì không đánh dấu xử lý được
    let phone = "0900000002";
    let user = reports.app.create_user(&reports.admin, phone).await;
    let permissions = json!({ "incidents.reports": rights(true, true, false, false) });
    reports
        .app
        .create_group(&reports.admin, "Báo sự cố", &[&user], permissions)
        .await;
    reports.report(1, "Cây đổ", Value::Null).await;
    let id = reports.list("").await[0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let caller = reports.app.caller(phone).await.on("incidents.reports");
    let uri = format!("{REPORTS}/{id}/resolution");
    let body = json!({ "isResolved": true });
    let refused = reports
        .app
        .send(Method::PUT, &uri, Some(&caller), Some(body))
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn open_count_ignores_resolved_incidents(db: PgPool) {
    let reports = Reports::new(db).await;
    reports.report(1, "Vỡ ống tưới", Value::Null).await;
    reports.report(2, "Máy bơm kêu to", Value::Null).await;
    let uri = format!("{REPORTS}/open-count");
    let count = async || reports.app.get(&uri, &reports.admin).await.body["count"].clone();
    assert_eq!(count().await, 2);

    let id = reports.list("").await[0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let body = json!({ "isResolved": true, "note": "" });
    reports
        .send(Method::PUT, &format!("/{id}/resolution"), body)
        .await;
    assert_eq!(count().await, 1);

    // Không có quyền Sự cố thì không đếm được
    let user_id = reports.app.create_user(&reports.admin, "0911111111").await;
    let permissions = json!({ "farm.plots": rights(true, false, false, false) });
    reports
        .app
        .create_group(&reports.admin, "Xem đồi", &[&user_id], permissions)
        .await;
    let viewer = reports
        .app
        .caller("0911111111")
        .await
        .on("incidents.reports");
    let denied = reports.app.get(&uri, &viewer).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}
