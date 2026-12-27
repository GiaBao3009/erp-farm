use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::User;

pub async fn list(db: impl PgExecutor<'_>, limit: i64, offset: i64) -> sqlx::Result<Vec<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT u.id, u.phone, u.full_name, u.is_active, u.must_change_password,
                  ARRAY(
                      SELECT g.name
                      FROM permission_group_users gu
                      JOIN permission_groups g ON g.id = gu.group_id
                      WHERE gu.user_id = u.id
                      ORDER BY g.name
                  ) AS "groups!"
           FROM users u
           ORDER BY u.full_name, u.id
           LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<User>> {
    sqlx::query_as!(
        User,
        r#"SELECT u.id, u.phone, u.full_name, u.is_active, u.must_change_password,
                  ARRAY(
                      SELECT g.name
                      FROM permission_group_users gu
                      JOIN permission_groups g ON g.id = gu.group_id
                      WHERE gu.user_id = u.id
                      ORDER BY g.name
                  ) AS "groups!"
           FROM users u
           WHERE u.id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn insert(
    db: impl PgExecutor<'_>,
    phone: &str,
    full_name: &str,
    password_hash: &str,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO users (phone, full_name, password_hash) VALUES ($1, $2, $3) RETURNING id",
        phone,
        full_name,
        password_hash
    )
    .fetch_one(db)
    .await
}

pub async fn update(
    db: impl PgExecutor<'_>,
    id: Uuid,
    phone: &str,
    full_name: &str,
    is_active: bool,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE users
         SET phone = $2, full_name = $3, is_active = $4, updated_at = now()
         WHERE id = $1",
        id,
        phone,
        full_name,
        is_active
    )
    .execute(db)
    .await?;
    Ok(())
}
