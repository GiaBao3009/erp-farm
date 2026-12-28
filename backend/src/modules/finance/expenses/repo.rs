use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Expense, ExpenseInput, OtherTotal};
use crate::shared::period::Period;

pub async fn list(
    db: impl PgExecutor<'_>,
    period: Period,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Expense>> {
    sqlx::query_as!(
        Expense,
        "SELECT e.id, e.spent_on, e.amount, e.note, u.full_name AS created_by_name
         FROM expenses e
         JOIN users u ON u.id = e.created_by
         WHERE e.spent_on BETWEEN $1 AND $2
         ORDER BY e.spent_on DESC, e.id DESC
         LIMIT $3 OFFSET $4",
        period.from,
        period.to,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn total(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<OtherTotal> {
    sqlx::query_as!(
        OtherTotal,
        r#"SELECT COALESCE(SUM(amount), 0) AS "amount!", COUNT(*) AS "count!"
           FROM expenses WHERE spent_on BETWEEN $1 AND $2"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &ExpenseInput,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO expenses (request_id, spent_on, amount, note, created_by)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.spent_on,
        input.amount,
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
    input: &ExpenseInput,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM expenses
               WHERE request_id = $1 AND spent_on = $2 AND amount = $3 AND note = $4
                 AND created_by = $5
           ) AS "exists!""#,
        input.request_id,
        input.spent_on,
        input.amount,
        input.note,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<ExpenseInput>> {
    sqlx::query_as!(
        ExpenseInput,
        "DELETE FROM expenses WHERE id = $1 RETURNING request_id, spent_on, amount, note",
        id
    )
    .fetch_optional(db)
    .await
}
