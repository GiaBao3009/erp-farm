use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{CapitalEntry, CapitalInput, CapitalKind, KindTotal};

pub async fn list(
    db: impl PgExecutor<'_>,
    kind: Option<CapitalKind>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<CapitalEntry>> {
    sqlx::query_as!(
        CapitalEntry,
        r#"SELECT id, kind AS "kind: CapitalKind", entered_on, amount, party, note
           FROM capital_entries
           WHERE $1::text IS NULL OR kind = $1
           ORDER BY entered_on DESC, id DESC
           LIMIT $2 OFFSET $3"#,
        kind as Option<CapitalKind>,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn totals(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<KindTotal>> {
    sqlx::query_as!(
        KindTotal,
        r#"SELECT kind AS "kind: CapitalKind", SUM(amount) AS "amount!"
           FROM capital_entries GROUP BY kind"#
    )
    .fetch_all(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &CapitalInput,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO capital_entries
             (request_id, kind, entered_on, amount, party, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.kind as CapitalKind,
        input.entered_on,
        input.amount,
        input.party,
        input.note,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Lần gửi trước với cùng mã có đúng nội dung này không.
pub async fn is_saved(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &CapitalInput,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM capital_entries
               WHERE request_id = $1 AND kind = $2 AND entered_on = $3 AND amount = $4
                 AND party = $5 AND note = $6 AND created_by = $7
           ) AS "exists!""#,
        input.request_id,
        input.kind as CapitalKind,
        input.entered_on,
        input.amount,
        input.party,
        input.note,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<CapitalInput>> {
    sqlx::query_as!(
        CapitalInput,
        r#"DELETE FROM capital_entries WHERE id = $1
           RETURNING request_id, kind AS "kind: CapitalKind", entered_on, amount, party, note"#,
        id
    )
    .fetch_optional(db)
    .await
}
