use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::Subscription;

pub async fn find_key(db: impl PgExecutor<'_>) -> sqlx::Result<Option<Vec<u8>>> {
    sqlx::query_scalar!("SELECT private_key FROM push_keys")
        .fetch_optional(db)
        .await
}

/// Đã có khóa thì giữ khóa cũ.
pub async fn insert_key(db: impl PgExecutor<'_>, private_key: &[u8]) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO push_keys (private_key) VALUES ($1) ON CONFLICT (id) DO NOTHING",
        private_key
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn is_enabled(db: impl PgExecutor<'_>, session_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
             SELECT 1 FROM push_subscriptions WHERE session_id = $1
           ) AS "is_enabled!""#,
        session_id
    )
    .fetch_one(db)
    .await
}

/// Một máy chỉ báo cho người đăng nhập sau cùng.
pub async fn delete_endpoint(db: impl PgExecutor<'_>, endpoint: &str) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM push_subscriptions WHERE endpoint = $1",
        endpoint
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn upsert(db: impl PgExecutor<'_>, subscription: &Subscription) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO push_subscriptions (session_id, endpoint, public_key, auth)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (session_id) DO UPDATE
         SET endpoint = EXCLUDED.endpoint, public_key = EXCLUDED.public_key, auth = EXCLUDED.auth",
        subscription.session_id,
        subscription.endpoint,
        subscription.public_key,
        subscription.auth
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, session_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM push_subscriptions WHERE session_id = $1",
        session_id
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Máy của những người đang xem được màn hình `screen_code`, trừ người vừa ghi.
pub async fn list_viewers(
    db: impl PgExecutor<'_>,
    screen_code: &str,
    except_user_id: Uuid,
) -> sqlx::Result<Vec<Subscription>> {
    sqlx::query_as!(
        Subscription,
        "SELECT p.session_id, p.endpoint, p.public_key, p.auth
         FROM push_subscriptions p
         JOIN sessions s ON s.id = p.session_id
         JOIN users u ON u.id = s.user_id
         WHERE s.expires_at > now() AND u.is_active AND u.id <> $2
           AND EXISTS (
               SELECT 1
               FROM permission_group_users gu
               JOIN permission_groups g ON g.id = gu.group_id
               LEFT JOIN permission_group_screens gs
                 ON gs.group_id = g.id AND gs.screen_code = $1 AND gs.can_view
               WHERE gu.user_id = u.id AND (g.is_system OR gs.group_id IS NOT NULL)
           )
         LIMIT 200",
        screen_code,
        except_user_id
    )
    .fetch_all(db)
    .await
}
