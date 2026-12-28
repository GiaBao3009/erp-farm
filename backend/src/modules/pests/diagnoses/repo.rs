use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{DiagnosisRow, DiagnosisSnapshot, NewDiagnosis, PlotOption};

pub async fn list(
    db: impl PgExecutor<'_>,
    days: Option<i32>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<DiagnosisRow>> {
    sqlx::query_as!(
        DiagnosisRow,
        r#"SELECT d.id, p.name AS "plot_name?", h.name AS "hill_name?", d.note, d.thumbnail,
                  u.full_name AS created_by_name, d.created_at
           FROM pest_diagnoses d
           LEFT JOIN plots p ON p.id = d.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           JOIN users u ON u.id = d.created_by
           WHERE $1::int IS NULL OR d.created_at >= now() - make_interval(days => $1)
           ORDER BY d.created_at DESC, d.id DESC
           LIMIT $2 OFFSET $3"#,
        days,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn list_plots(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<PlotOption>> {
    sqlx::query_as!(
        PlotOption,
        "SELECT p.id, p.name, h.name AS hill_name
         FROM plots p
         JOIN hills h ON h.id = p.hill_id
         WHERE p.is_active
         ORDER BY h.name, p.name, p.id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

pub async fn find_photo(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Vec<u8>>> {
    sqlx::query_scalar!("SELECT photo FROM pest_diagnoses WHERE id = $1", id)
        .fetch_optional(db)
        .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &NewDiagnosis,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO pest_diagnoses (request_id, plot_id, note, photo, thumbnail, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.plot_id,
        input.note,
        input.photo,
        input.thumbnail,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Trả về phần chữ của dòng vừa xóa, `None` khi không có dòng này.
pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<DiagnosisSnapshot>> {
    sqlx::query_as!(
        DiagnosisSnapshot,
        "DELETE FROM pest_diagnoses WHERE id = $1 RETURNING plot_id, note, created_at",
        id
    )
    .fetch_optional(db)
    .await
}
