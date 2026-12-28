mod common;

use axum::http::{Method, StatusCode};
use farm_erp_api::auth;
use serde_json::json;
use sqlx::PgPool;

use common::{ADMIN_PHONE, PASSWORD, TestApp};

const USER_PHONE: &str = "0900000002";

#[sqlx::test]
async fn login_sets_secure_cookie_and_returns_permissions(db: PgPool) {
    let app = TestApp::new(db);
    app.admin().await;

    let response = app.login("+84 900 000 001", PASSWORD).await;

    assert_eq!(response.status, StatusCode::OK);
    let cookie = response.set_cookie.unwrap();
    for flag in ["HttpOnly", "SameSite=Lax", "Secure", "Path=/api"] {
        assert!(cookie.contains(flag), "{cookie}");
    }
    assert_eq!(
        response.body["permissions"]["settings.users"]["update"],
        true
    );
    assert!(!response.body.to_string().contains("argon2"));
}

#[sqlx::test]
async fn wrong_password_and_unknown_phone_look_the_same(db: PgPool) {
    let app = TestApp::new(db);
    app.admin().await;

    let wrong = app.login(ADMIN_PHONE, "sai-mat-khau").await;
    let unknown = app.login("0999999999", PASSWORD).await;

    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!((wrong.status, wrong.body), (unknown.status, unknown.body));
}

#[sqlx::test]
async fn account_is_locked_after_five_wrong_passwords(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    app.create_user(&admin, USER_PHONE).await;

    for _ in 0..5 {
        app.login(USER_PHONE, "sai-mat-khau").await;
    }
    assert_eq!(
        app.login(USER_PHONE, PASSWORD).await.status,
        StatusCode::UNAUTHORIZED
    );

    // Hết 15 phút thì vào lại được
    sqlx::query("UPDATE users SET locked_until = now() - INTERVAL '1 second' WHERE phone = $1")
        .bind(USER_PHONE)
        .execute(&app.db)
        .await
        .unwrap();
    assert_eq!(app.login(USER_PHONE, PASSWORD).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn admin_is_never_locked_by_wrong_passwords(db: PgPool) {
    let app = TestApp::new(db);
    app.admin().await;

    for _ in 0..6 {
        let wrong = app.login(ADMIN_PHONE, "sai-mat-khau").await;
        assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(
        app.login(ADMIN_PHONE, PASSWORD).await.status,
        StatusCode::OK
    );

    // Đang bị khóa từ bản cũ thì cũng vào được ngay
    sqlx::query("UPDATE users SET locked_until = now() + INTERVAL '15 minutes'")
        .execute(&app.db)
        .await
        .unwrap();
    assert_eq!(
        app.login(ADMIN_PHONE, PASSWORD).await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn first_admin_must_change_password_before_anything_else(db: PgPool) {
    let app = TestApp::new(db);
    auth::service::create_first_admin(&app.db, ADMIN_PHONE, PASSWORD.into())
        .await
        .unwrap();
    let admin = app.caller(ADMIN_PHONE).await.on("settings.users");

    let blocked = app.get("/api/settings/users", &admin).await;
    assert_eq!(blocked.body["code"], "PASSWORD_CHANGE_REQUIRED");

    let changed = app
        .send(
            Method::POST,
            "/api/auth/change-password",
            Some(&admin),
            Some(json!({ "currentPassword": PASSWORD, "newPassword": "mat-khau-moi" })),
        )
        .await;
    assert_eq!(changed.status, StatusCode::NO_CONTENT);

    // Phiên cũ hết hiệu lực, đăng nhập bằng mật khẩu mới thì dùng được
    let old_session = app.get("/api/settings/users", &admin).await;
    assert_eq!(old_session.status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        app.login(ADMIN_PHONE, "mat-khau-moi").await.status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn first_admin_is_created_only_once(db: PgPool) {
    let app = TestApp::new(db);
    app.admin().await;

    let created = auth::service::create_first_admin(&app.db, "0900000099", PASSWORD.into())
        .await
        .unwrap();

    assert!(!created);
}

#[sqlx::test]
async fn logout_and_expiry_end_the_session(db: PgPool) {
    let app = TestApp::new(db);
    let first = app.admin().await;
    let second = app.caller(ADMIN_PHONE).await;

    app.send(Method::POST, "/api/auth/logout", Some(&first), None)
        .await;
    assert_eq!(
        app.get("/api/auth/me", &first).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app.get("/api/auth/me", &second).await.status,
        StatusCode::OK
    );

    sqlx::query("UPDATE sessions SET expires_at = now()")
        .execute(&app.db)
        .await
        .unwrap();
    assert_eq!(
        app.get("/api/auth/me", &second).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn invalid_json_returns_error_in_common_format(db: PgPool) {
    let app = TestApp::new(db);

    let response = app
        .send(
            Method::POST,
            "/api/auth/login",
            None,
            Some(json!({ "phone": 1 })),
        )
        .await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response.body["code"], "INVALID_JSON");
}
