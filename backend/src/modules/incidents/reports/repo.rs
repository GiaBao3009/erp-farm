use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{IncidentRow, IncidentSnapshot, OpenIncident, PlotOption};
use crate::shared::photo::Photo;

pub async fn count_open(db: impl PgExecutor<'_>) -> sqlx::Result<i64> {
    sqlx::query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM incidents WHERE resolved_at IS NULL"#)
        .fetch_one(db)
        .await
}

/// Chưa xử lý đứng trước, rồi tới mới nhất.
pub async fn list(
    db: impl PgExecutor<'_>,
    is_resolved: Option<bool>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<IncidentRow>> {
    sqlx::query_as!(
        IncidentRow,
        r#"SELECT i.id, i.description, h.name AS "hill_name?", i.thumbnail,
                  u.full_name AS created_by_name, i.created_at,
                  r.full_name AS "resolved_by_name?", i.resolved_at, i.resolution_note
           FROM incidents i
           LEFT JOIN plots p ON p.id = i.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           JOIN users u ON u.id = i.created_by
           LEFT JOIN users r ON r.id = i.resolved_by
           WHERE $1::boolean IS NULL OR (i.resolved_at IS NOT NULL) = $1
           ORDER BY i.resolved_at IS NOT NULL, i.created_at DESC, i.id DESC
           LIMIT $2 OFFSET $3"#,
        is_resolved,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn list_plots(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<PlotOption>> {
    sqlx::query_as!(
        PlotOption,
        "SELECT p.id, h.name AS hill_name
         FROM plots p
         JOIN hills h ON h.id = p.hill_id
         WHERE p.is_active
         ORDER BY h.name, p.name, p.id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

pub async fn find_hill_name(
    db: impl PgExecutor<'_>,
    plot_id: Uuid,
) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar!(
        "SELECT h.name FROM plots p JOIN hills h ON h.id = p.hill_id WHERE p.id = $1",
        plot_id
    )
    .fetch_optional(db)
    .await
}

pub async fn find_photo(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Vec<u8>>> {
    let photo = sqlx::query_scalar!("SELECT photo FROM incidents WHERE id = $1", id)
        .fetch_optional(db)
        .await?;
    Ok(photo.flatten())
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    request_id: Uuid,
    description: &str,
    plot_id: Option<Uuid>,
    photo: Option<&Photo>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO incidents (request_id, description, plot_id, photo, thumbnail, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        request_id,
        description,
        plot_id,
        photo.map(|photo| photo.photo.as_slice()),
        photo.map(|photo| photo.thumbnail.as_slice()),
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Đọc và khóa dòng để hai người không cùng đổi.
pub async fn lock(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<IncidentSnapshot>> {
    sqlx::query_as!(
        IncidentSnapshot,
        "SELECT description, plot_id, created_at, resolved_at, resolution_note
         FROM incidents WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

/// `resolved_by` trống là mở lại.
pub async fn set_resolved(
    db: impl PgExecutor<'_>,
    id: Uuid,
    resolved_by: Option<Uuid>,
    note: &str,
) -> sqlx::Result<IncidentSnapshot> {
    sqlx::query_as!(
        IncidentSnapshot,
        "UPDATE incidents
         SET resolved_by = $2, resolved_at = CASE WHEN $2::uuid IS NOT NULL THEN now() END,
             resolution_note = $3
         WHERE id = $1
         RETURNING description, plot_id, created_at, resolved_at, resolution_note",
        id,
        resolved_by,
        note
    )
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM incidents WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn list_open(db: impl PgExecutor<'_>, limit: i64) -> sqlx::Result<Vec<OpenIncident>> {
    sqlx::query_as!(
        OpenIncident,
        r#"SELECT i.id, i.description, h.name AS "hill_name?"
           FROM incidents i
           LEFT JOIN plots p ON p.id = i.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE i.resolved_at IS NULL
           ORDER BY i.created_at DESC, i.id DESC
           LIMIT $1"#,
        limit
    )
    .fetch_all(db)
    .await
}
