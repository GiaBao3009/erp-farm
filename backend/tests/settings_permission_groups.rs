mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, PASSWORD, TestApp, rights};

const GROUPS: &str = "/api/settings/permission-groups";
const USERS: &str = "/api/settings/users";
const STAFF_PHONE: &str = "0911111111";

/// Một nhân viên thuộc 1 nhóm có `permissions`. Trả về (quản trị, nhân viên, id nhân viên, id nhóm).
async fn setup(app: &TestApp, permissions: Value) -> (Caller, Caller, String, String) {
    let admin = app.admin().await.on("settings.permission-groups");
    let staff_id = app.create_user(&admin, STAFF_PHONE).await;
    let group_id = app
        .create_group(&admin, "Nhóm A", &[&staff_id], permissions)
        .await;
    let staff = app.caller(STAFF_PHONE).await;
    (admin, staff, staff_id, group_id)
}

#[sqlx::test]
async fn each_action_is_checked_separately(db: PgPool) {
    let app = TestApp::new(db);
    let permissions = json!({ "settings.users": rights(true, false, false, false) });
    let (_, staff, staff_id, _) = setup(&app, permissions).await;
    let staff = staff.on("settings.users");

    let new_user = json!({ "phone": "0933333333", "fullName": "B", "password": PASSWORD });
    let edit = json!({ "phone": STAFF_PHONE, "fullName": "B", "isActive": true });
    let uri = format!("{USERS}/{staff_id}");

    assert_eq!(app.get(USERS, &staff).await.status, StatusCode::OK);
    let created = app
        .send(Method::POST, USERS, Some(&staff), Some(new_user))
        .await;
    let updated = app.send(Method::PUT, &uri, Some(&staff), Some(edit)).await;
    assert_eq!(created.status, StatusCode::FORBIDDEN);
    assert_eq!(updated.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn forged_screen_header_does_not_open_other_apis(db: PgPool) {
    let app = TestApp::new(db);
    let permissions = json!({ "farm.plots": rights(true, true, true, true) });
    let (_, staff, ..) = setup(&app, permissions).await;

    // Có đủ quyền ở farm.plots, nhưng API người dùng không thuộc màn hình đó
    let forged = app.get(USERS, &staff.on("farm.plots")).await;
    let no_right = app.get(USERS, &staff.on("settings.users")).await;
    let missing = app.get(USERS, &staff.on("")).await;

    for response in [forged, no_right, missing] {
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}

#[sqlx::test]
async fn permissions_add_up_and_change_immediately(db: PgPool) {
    let app = TestApp::new(db);
    let first = json!({ "farm.plots": rights(true, false, false, false) });
    let (admin, staff, staff_id, group_id) = setup(&app, first).await;
    let second = json!({ "farm.plots": rights(true, true, false, false) });
    app.create_group(&admin, "Nhóm B", &[&staff_id], second)
        .await;

    let me = app.get("/api/auth/me", &staff).await;
    assert_eq!(
        me.body["permissions"],
        json!({ "farm.plots": rights(true, true, false, false) })
    );

    // Bỏ hết quyền ở nhóm A thì vẫn còn quyền của nhóm B, không cần đăng nhập lại
    let body = json!({ "name": "Nhóm A", "userIds": [], "permissions": {} });
    app.send(
        Method::PUT,
        &format!("{GROUPS}/{group_id}"),
        Some(&admin),
        Some(body),
    )
    .await;
    let me = app.get("/api/auth/me", &staff).await;
    assert_eq!(me.body["permissions"]["farm.plots"]["create"], true);
}

#[sqlx::test]
async fn invalid_permissions_are_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.permission-groups");
    let create = |name: &str, user_ids: Value, permissions: Value| {
        let body = json!({ "name": name, "userIds": user_ids, "permissions": permissions });
        app.send(Method::POST, GROUPS, Some(&admin), Some(body))
    };
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;

    // Có Thêm mà không có Xem
    let no_view = json!({ "farm.plots": rights(false, true, false, false) });
    assert_eq!(create("A", json!([]), no_view).await.status, unprocessable);
    // Màn hình không có thật
    let unknown = json!({ "khong.co": rights(true, false, false, false) });
    assert_eq!(create("A", json!([]), unknown).await.status, unprocessable);
    // Màn hình chỉ xem mà cấp quyền Xóa
    let unsupported = json!({ "weather.forecast": rights(true, false, false, true) });
    assert_eq!(
        create("A", json!([]), unsupported).await.status,
        unprocessable
    );
    // Người dùng không tồn tại
    let ghost = json!(["00000000-0000-0000-0000-000000000000"]);
    assert_eq!(create("A", ghost, json!({})).await.status, unprocessable);
    // Trùng tên
    assert_eq!(
        create("Quản trị", json!([]), json!({})).await.status,
        StatusCode::CONFLICT
    );

    // Tất cả đều rollback, chỉ còn 2 nhóm có sẵn: Quản trị, Cổ đông góp vốn
    assert_eq!(
        app.get(GROUPS, &admin).await.body.as_array().unwrap().len(),
        2
    );
}

#[sqlx::test]
async fn group_manager_cannot_grant_more_than_they_have(db: PgPool) {
    let app = TestApp::new(db);
    let own = json!({ "settings.permission-groups": rights(true, true, true, true) });
    let (admin, staff, staff_id, group_id) = setup(&app, own.clone()).await;
    let staff = staff.on("settings.permission-groups");
    let stronger = json!({
        "settings.permission-groups": rights(true, true, true, true),
        "farm.plots": rights(true, true, true, true),
    });
    let other_id = app
        .create_group(&admin, "Tài chính", &[], stronger.clone())
        .await;
    let groups = app.get(GROUPS, &admin).await.body;
    let admin_group = groups
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["isSystem"] == true)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Tự thêm quyền vào nhóm của mình, tạo nhóm mạnh hơn, tự vào nhóm mạnh hơn, tự vào nhóm Quản trị
    let attempts = [
        (
            Method::PUT,
            format!("{GROUPS}/{group_id}"),
            stronger.clone(),
        ),
        (Method::POST, GROUPS.to_string(), stronger),
        (Method::PUT, format!("{GROUPS}/{other_id}"), json!({})),
        (Method::PUT, format!("{GROUPS}/{admin_group}"), json!({})),
    ];
    for (method, uri, permissions) in attempts {
        let body = json!({ "name": "X", "userIds": [staff_id], "permissions": permissions });
        let response = app.send(method, &uri, Some(&staff), Some(body)).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN, "{uri}");
    }
    assert_eq!(
        app.get("/api/auth/me", &staff).await.body["permissions"],
        own
    );
}

#[sqlx::test]
async fn admin_group_keeps_an_active_admin_and_cannot_be_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("settings.permission-groups");
    let locked_id = app.create_user(&admin, STAFF_PHONE).await;
    sqlx::query("UPDATE users SET is_active = FALSE WHERE phone = $1")
        .bind(STAFF_PHONE)
        .execute(&app.db)
        .await
        .unwrap();
    let groups = app.get(GROUPS, &admin).await.body;
    let uri = format!("{GROUPS}/{}", groups[0]["id"].as_str().unwrap());

    for user_ids in [json!([]), json!([locked_id])] {
        let body = json!({ "name": "Quản trị", "userIds": user_ids, "permissions": {} });
        let response = app.send(Method::PUT, &uri, Some(&admin), Some(body)).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let deleted = app.send(Method::DELETE, &uri, Some(&admin), None).await;
    assert_eq!(deleted.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(app.get(GROUPS, &admin).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn deleting_a_group_removes_its_rights(db: PgPool) {
    let app = TestApp::new(db);
    let permissions = json!({ "farm.plots": rights(true, false, false, false) });
    let (admin, staff, _, group_id) = setup(&app, permissions).await;

    let uri = format!("{GROUPS}/{group_id}");
    let deleted = app.send(Method::DELETE, &uri, Some(&admin), None).await;

    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert_eq!(
        app.get("/api/auth/me", &staff).await.body["permissions"],
        json!({})
    );
}
