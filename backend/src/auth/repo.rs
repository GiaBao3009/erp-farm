use sqlx::PgExecutor;
use uuid::Uuid;

use super::{
    model::{LoginAttempt, SessionUser},
    permission::{ActionSet, ScreenPermissions},
};

/// Tính trước một lần đăng nhập sai rồi mới trả mật khẩu băm ra để so. Làm trong 1 câu UPDATE
/// để gửi nhiều request cùng lúc cũng không vượt được giới hạn. Sai 5 lần thì khóa 15 phút,
/// riêng người trong nhóm Quản trị thì không khóa (Hy chốt 29/12/2026).
pub async fn start_login(
    db: impl PgExecutor<'_>,
    phone: &str,
) -> sqlx::Result<Option<LoginAttempt>> {
    sqlx::query_as!(
        LoginAttempt,
        "UPDATE users u
         SET failed_login_count = CASE WHEN u.locked_until IS NULL THEN u.failed_login_count + 1 ELSE 1 END,
             locked_until = CASE
                 WHEN NOT target.is_admin AND u.locked_until IS NULL AND u.failed_login_count + 1 >= 5
                 THEN now() + INTERVAL '15 minutes'
             END
         FROM (
             SELECT found.id, EXISTS (
                 SELECT 1
                 FROM permission_group_users gu
                 JOIN permission_groups g ON g.id = gu.group_id
                 WHERE gu.user_id = found.id AND g.is_system
             ) AS is_admin
             FROM users found
             WHERE found.phone = $1
         ) target
         WHERE u.id = target.id AND u.is_active
           AND (target.is_admin OR u.locked_until IS NULL OR u.locked_until <= now())
         RETURNING u.id, u.password_hash",
        phone
    )
    .fetch_optional(db)
    .await
}

pub async fn clear_failed_logins(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users SET failed_login_count = 0, locked_until = NULL WHERE id = $1",
        user_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn insert_session(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    token_hash: &[u8],
    days: i32,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO sessions (user_id, token_hash, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
        user_id,
        token_hash,
        days
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_expired_sessions(db: impl PgExecutor<'_>) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_session(db: impl PgExecutor<'_>, token_hash: &[u8]) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE token_hash = $1", token_hash)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_user_sessions(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user_id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn find_session_user(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<Option<SessionUser>> {
    sqlx::query_as!(
        SessionUser,
        "SELECT u.id, u.phone, u.full_name, u.must_change_password
         FROM sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = $1 AND s.expires_at > now() AND u.is_active",
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub async fn find_session_id(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
        token_hash
    )
    .fetch_optional(db)
    .await
}

pub async fn is_admin(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1
             FROM permission_group_users gu
             JOIN permission_groups g ON g.id = gu.group_id
             WHERE gu.user_id = $1 AND g.is_system
           ) AS "is_admin!""#,
        user_id
    )
    .fetch_one(db)
    .await
}

/// Một người ở nhiều nhóm thì được cộng quyền của mọi nhóm.
pub async fn list_user_permissions(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
) -> sqlx::Result<ScreenPermissions> {
    let rows = sqlx::query!(
        r#"SELECT gs.screen_code,
                  bool_or(gs.can_view) AS "view!",
                  bool_or(gs.can_create) AS "create!",
                  bool_or(gs.can_update) AS "update!",
                  bool_or(gs.can_delete) AS "delete!"
           FROM permission_group_users gu
           JOIN permission_group_screens gs ON gs.group_id = gu.group_id
           WHERE gu.user_id = $1
           GROUP BY gs.screen_code"#,
        user_id
    )
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let set = ActionSet {
                view: row.view,
                create: row.create,
                update: row.update,
                delete: row.delete,
            };
            (row.screen_code, set)
        })
        .collect())
}

pub async fn find_password_hash(db: impl PgExecutor<'_>, user_id: Uuid) -> sqlx::Result<String> {
    sqlx::query_scalar!("SELECT password_hash FROM users WHERE id = $1", user_id)
        .fetch_one(db)
        .await
}

pub async fn update_password(
    db: impl PgExecutor<'_>,
    user_id: Uuid,
    password_hash: &str,
    must_change_password: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users
         SET password_hash = $2, must_change_password = $3, failed_login_count = 0,
             locked_until = NULL, updated_at = now()
         WHERE id = $1",
        user_id,
        password_hash,
        must_change_password
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Tạo tài khoản quản trị đầu tiên. Đã có người dùng thì không làm gì.
pub async fn insert_first_admin(
    db: impl PgExecutor<'_>,
    phone: &str,
    password_hash: &str,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "WITH new_user AS (
             INSERT INTO users (phone, full_name, password_hash)
             SELECT $1, 'Quản trị', $2
             WHERE NOT EXISTS (SELECT 1 FROM users)
             RETURNING id
         )
         INSERT INTO permission_group_users (group_id, user_id)
         SELECT g.id, new_user.id
         FROM permission_groups g, new_user
         WHERE g.is_system",
        phone,
        password_hash
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn has_users(db: impl PgExecutor<'_>) -> sqlx::Result<bool> {
    sqlx::query_scalar!(r#"SELECT EXISTS (SELECT 1 FROM users) AS "has_users!""#)
        .fetch_one(db)
        .await
}
