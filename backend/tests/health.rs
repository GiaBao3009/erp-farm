mod common;

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use common::TestApp;

#[sqlx::test]
async fn health_is_ok_when_database_responds(db: PgPool) {
    let response = TestApp::new(db)
        .send(Method::GET, "/api/health", None, None)
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.body, json!({ "status": "ok" }));
}

#[sqlx::test]
async fn database_error_is_not_leaked(db: PgPool) {
    db.close().await;
    let response = TestApp::new(db)
        .send(Method::GET, "/api/health", None, None)
        .await;

    assert_eq!(response.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        response.body,
        json!({ "code": "INTERNAL", "message": "Lỗi hệ thống" })
    );
}

#[sqlx::test]
async fn unknown_route_returns_json_not_found(db: PgPool) {
    let response = TestApp::new(db)
        .send(Method::GET, "/api/khong-co", None, None)
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(response.body["code"], "NOT_FOUND");
}
