use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{GroupRow, PermissionGroupSummary};
use crate::auth::permission::{ActionSet, ScreenPermissions};

pub async fn list(
    db: impl PgExecutor<'_>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<PermissionGroupSummary>> {
    sqlx::query_as!(
        PermissionGroupSummary,
        r#"SELECT g.id, g.name, g.is_system,
                  (SELECT count(*) FROM permission_group_users gu WHERE gu.group_id = g.id)
                      AS "user_count!"
           FROM permission_groups g
           ORDER BY g.is_system DESC, g.name, g.id
           LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

/// Khóa dòng để hai người sửa cùng một nhóm không ghi đè lẫn nhau giữa chừng.
pub async fn lock_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<GroupRow>> {
    sqlx::query_as!(
        GroupRow,
        "SELECT id, name, is_system FROM permission_groups WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<GroupRow>> {
    sqlx::query_as!(
        GroupRow,
        "SELECT id, name, is_system FROM permission_groups WHERE id = $1",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn lock_system_group(db: impl PgExecutor<'_>) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!("SELECT id FROM permission_groups WHERE is_system FOR UPDATE")
        .fetch_one(db)
        .await
}

pub async fn count_active_users(db: impl PgExecutor<'_>, group_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!"
           FROM permission_group_users gu
           JOIN users u ON u.id = gu.user_id
           WHERE gu.group_id = $1 AND u.is_active"#,
        group_id
    )
    .fetch_one(db)
    .await
}

pub async fn list_user_ids(db: impl PgExecutor<'_>, group_id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT user_id FROM permission_group_users WHERE group_id = $1 ORDER BY user_id",
        group_id
    )
    .fetch_all(db)
    .await
}

pub async fn list_permissions(
    db: impl PgExecutor<'_>,
    group_id: Uuid,
) -> sqlx::Result<ScreenPermissions> {
    let rows = sqlx::query!(
        "SELECT screen_code, can_view, can_create, can_update, can_delete
         FROM permission_group_screens
         WHERE group_id = $1",
        group_id
    )
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            let set = ActionSet {
                view: row.can_view,
                create: row.can_create,
                update: row.can_update,
                delete: row.can_delete,
            };
            (row.screen_code, set)
        })
        .collect())
}

pub async fn insert(db: impl PgExecutor<'_>, name: &str) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO permission_groups (name) VALUES ($1) RETURNING id",
        name
    )
    .fetch_one(db)
    .await
}

pub async fn update_name(db: impl PgExecutor<'_>, id: Uuid, name: &str) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE permission_groups SET name = $2, updated_at = now() WHERE id = $1",
        id,
        name
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM permission_groups WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_users(db: impl PgExecutor<'_>, group_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM permission_group_users WHERE group_id = $1",
        group_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn insert_users(
    db: impl PgExecutor<'_>,
    group_id: Uuid,
    user_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO permission_group_users (group_id, user_id)
         SELECT $1, user_id FROM unnest($2::uuid[]) AS user_id
         ON CONFLICT DO NOTHING",
        group_id,
        user_ids
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_permissions(db: impl PgExecutor<'_>, group_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM permission_group_screens WHERE group_id = $1",
        group_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn insert_permissions(
    db: impl PgExecutor<'_>,
    group_id: Uuid,
    permissions: &ScreenPermissions,
) -> sqlx::Result<()> {
    let codes: Vec<String> = permissions.keys().cloned().collect();
    let column = |pick: fn(&ActionSet) -> bool| permissions.values().map(pick).collect::<Vec<_>>();

    sqlx::query!(
        "INSERT INTO permission_group_screens
             (group_id, screen_code, can_view, can_create, can_update, can_delete)
         SELECT $1, * FROM unnest($2::text[], $3::bool[], $4::bool[], $5::bool[], $6::bool[])",
        group_id,
        &codes,
        &column(|set| set.view),
        &column(|set| set.create),
        &column(|set| set.update),
        &column(|set| set.delete)
    )
    .execute(db)
    .await?;
    Ok(())
}
