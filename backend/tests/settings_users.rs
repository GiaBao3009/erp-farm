mod common;

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use common::{ADMIN_PHONE, PASSWORD, TestApp, rights};

const USERS: &str = "/api/settings/users";
const STAFF_PHONE: &str = "0911111111";

#[sqlx::test]
async fn admin_creates_updates_and_lists_users(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.users");
    let id = app.create_user(&admin, STAFF_PHONE).await;

    let updated = app
        .send(
            Method::PUT,
            &format!("{USERS}/{id}"),
            Some(&admin),
            Some(json!({ "phone": "0922.222.222", "fullName": " Tổ trưởng A ", "isActive": true })),
        )
        .await;

    assert_eq!(updated.status, StatusCode::OK);
    assert_eq!(updated.body["phone"], "0922222222");
    assert_eq!(updated.body["fullName"], "Tổ trưởng A");
    assert_eq!(
        app.get(USERS, &admin).await.body.as_array().unwrap().len(),
        2
    );

    // Nhật ký giữ số cũ và số mới, không có mật khẩu
    let (before, after): (String, String) = sqlx::query_as(
        "SELECT before_data::text, after_data::text FROM audit_logs WHERE action = 'update'",
    )
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert!(before.contains(STAFF_PHONE) && after.contains("0922222222"));
    assert!(!after.contains("argon2"));
}

#[sqlx::test]
async fn invalid_input_is_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.users");
    let create = |phone: &str, name: &str, password: &str| {
        let body = json!({ "phone": phone, "fullName": name, "password": password });
        app.send(Method::POST, USERS, Some(&admin), Some(body))
    };

    assert_eq!(
        create("123", "A", PASSWORD).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        create(STAFF_PHONE, " ", PASSWORD).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        create(STAFF_PHONE, "A", "ngan").await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        create(ADMIN_PHONE, "A", PASSWORD).await.status,
        StatusCode::CONFLICT
    );
}

#[sqlx::test]
async fn locking_a_user_ends_their_session(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.users");
    let id = app.create_user(&admin, STAFF_PHONE).await;
    let staff = app.caller(STAFF_PHONE).await;

    let body = json!({ "phone": STAFF_PHONE, "fullName": "A", "isActive": false });
    app.send(
        Method::PUT,
        &format!("{USERS}/{id}"),
        Some(&admin),
        Some(body),
    )
    .await;

    assert_eq!(
        app.get("/api/auth/me", &staff).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.login(STAFF_PHONE, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn admin_cannot_lock_self(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.users");
    let id = app.get("/api/auth/me", &admin).await.body["id"].clone();

    let body = json!({ "phone": ADMIN_PHONE, "fullName": "A", "isActive": false });
    let uri = format!("{USERS}/{}", id.as_str().unwrap());
    let response = app.send(Method::PUT, &uri, Some(&admin), Some(body)).await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn reset_password_forces_change_and_ends_sessions(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.users");
    let id = app.create_user(&admin, STAFF_PHONE).await;
    let staff = app.caller(STAFF_PHONE).await;

    let uri = format!("{USERS}/{id}/reset-password");
    let body = json!({ "password": "mat-khau-tam" });
    let response = app.send(Method::POST, &uri, Some(&admin), Some(body)).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(
        app.get("/api/auth/me", &staff).await.status,
        StatusCode::UNAUTHORIZED
    );
    let login = app.login(STAFF_PHONE, "mat-khau-tam").await;
    assert_eq!(login.body["mustChangePassword"], true);
}

#[sqlx::test]
async fn user_manager_cannot_take_over_admin(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let admin_id = app.get("/api/auth/me", &admin).await.body["id"].clone();
    let staff_id = app.create_user(&admin, STAFF_PHONE).await;
    let permissions = json!({ "settings.users": rights(true, true, true, false) });
    app.create_group(&admin, "Quản lý người dùng", &[&staff_id], permissions)
        .await;
    let staff = app.caller(STAFF_PHONE).await.on("settings.users");

    let uri = format!("{USERS}/{}", admin_id.as_str().unwrap());
    let update = json!({ "phone": "0955555555", "fullName": "A", "isActive": true });
    let reset = json!({ "password": "chiem-tai-khoan" });

    let updated = app
        .send(Method::PUT, &uri, Some(&staff), Some(update))
        .await;
    let reset = app
        .send(
            Method::POST,
            &format!("{uri}/reset-password"),
            Some(&staff),
            Some(reset),
        )
        .await;

    assert_eq!(updated.status, StatusCode::FORBIDDEN);
    assert_eq!(reset.status, StatusCode::FORBIDDEN);
    assert_eq!(
        app.login(ADMIN_PHONE, PASSWORD).await.status,
        StatusCode::OK
    );
}
