use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Expense, ExpenseInput, OtherTotal};
use crate::shared::{money_source::PaidFrom, period::Period};

pub async fn list(
    db: impl PgExecutor<'_>,
    period: Period,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Expense>> {
    sqlx::query_as!(
        Expense,
        r#"SELECT e.id, e.spent_on, e.amount, e.note, e.paid_from AS "paid_from: PaidFrom",
                e.payer, u.full_name AS created_by_name
         FROM expenses e
         JOIN users u ON u.id = e.created_by
         WHERE e.spent_on BETWEEN $1 AND $2
         ORDER BY e.spent_on DESC, e.id DESC
         LIMIT $3 OFFSET $4"#,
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
    payable_id: Option<Uuid>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO expenses
             (request_id, spent_on, amount, note, created_by, paid_from, payer, payable_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.spent_on,
        input.amount,
        input.note,
        created_by,
        input.paid_from as PaidFrom,
        input.payer,
        payable_id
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
                 AND created_by = $5 AND paid_from = $6 AND payer = $7
           ) AS "exists!""#,
        input.request_id,
        input.spent_on,
        input.amount,
        input.note,
        created_by,
        input.paid_from as PaidFrom,
        input.payer
    )
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<ExpenseInput>> {
    sqlx::query_as!(
        ExpenseInput,
        r#"DELETE FROM expenses WHERE id = $1
           RETURNING request_id, spent_on, amount, note, paid_from AS "paid_from: PaidFrom",
                     payer"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Khóa dòng để hai người không cùng sửa. Trả về khoản cũ và khoản còn phải trả nối với nó.
pub async fn lock(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<(ExpenseInput, Option<Uuid>)>> {
    let row = sqlx::query!(
        r#"SELECT request_id, spent_on, amount, note, paid_from AS "paid_from: PaidFrom", payer,
                  payable_id
           FROM expenses WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|row| {
        let expense = ExpenseInput {
            request_id: row.request_id,
            spent_on: row.spent_on,
            amount: row.amount,
            note: row.note,
            paid_from: row.paid_from,
            payer: row.payer,
        };
        (expense, row.payable_id)
    }))
}

pub async fn update(db: impl PgExecutor<'_>, id: Uuid, input: &ExpenseInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE expenses
         SET spent_on = $2, amount = $3, note = $4, paid_from = $5, payer = $6
         WHERE id = $1",
        id,
        input.spent_on,
        input.amount,
        input.note,
        input.paid_from as PaidFrom,
        input.payer
    )
    .execute(db)
    .await?;
    Ok(())
}
