use rust_decimal::Decimal;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Payable, PayableInput, PayableKind};

/// Khoản chưa trả xong đứng trước, gần tới hẹn đứng đầu.
pub async fn list(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Payable>> {
    sqlx::query_as!(
        Payable,
        r#"SELECT p.id, p.kind AS "kind: PayableKind", p.party, p.amount, t.paid AS "paid!",
                  p.amount - t.paid AS "left!", p.incurred_on, p.due_on,
                  p.due_on - (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS days_left, p.note
           FROM payables p
           CROSS JOIN LATERAL (
               SELECT COALESCE((SELECT SUM(amount) FROM capital_entries WHERE payable_id = p.id), 0)
                    + COALESCE((SELECT SUM(amount) FROM expenses WHERE payable_id = p.id), 0)
                      AS paid
           ) t
           ORDER BY p.amount <= t.paid, p.due_on NULLS LAST, p.incurred_on DESC, p.id"#
    )
    .fetch_all(db)
    .await
}

/// Khóa dòng để hai người không cùng trả.
pub async fn lock(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<PayableInput>> {
    sqlx::query_as!(
        PayableInput,
        r#"SELECT request_id, kind AS "kind: PayableKind", party, amount, incurred_on, due_on, note
           FROM payables WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn paid(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Decimal> {
    sqlx::query_scalar!(
        r#"SELECT COALESCE((SELECT SUM(amount) FROM capital_entries WHERE payable_id = $1), 0)
                + COALESCE((SELECT SUM(amount) FROM expenses WHERE payable_id = $1), 0)
                  AS "paid!""#,
        id
    )
    .fetch_one(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &PayableInput,
    movement_id: Option<Uuid>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO payables
             (request_id, kind, party, amount, incurred_on, due_on, note, movement_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.kind as PayableKind,
        input.party,
        input.amount,
        input.incurred_on,
        input.due_on,
        input.note,
        movement_id,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Lần gửi trước với cùng mã có đúng nội dung này không.
pub async fn is_saved(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &PayableInput,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM payables
               WHERE request_id = $1 AND kind = $2 AND party = $3 AND amount = $4
                 AND incurred_on = $5 AND due_on IS NOT DISTINCT FROM $6 AND note = $7
                 AND created_by = $8
           ) AS "exists!""#,
        input.request_id,
        input.kind as PayableKind,
        input.party,
        input.amount,
        input.incurred_on,
        input.due_on,
        input.note,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn update(db: impl PgExecutor<'_>, id: Uuid, input: &PayableInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE payables
         SET kind = $2, party = $3, amount = $4, incurred_on = $5, due_on = $6, note = $7
         WHERE id = $1",
        id,
        input.kind as PayableKind,
        input.party,
        input.amount,
        input.incurred_on,
        input.due_on,
        input.note
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM payables WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn find_by_movement(
    db: impl PgExecutor<'_>,
    movement_id: Uuid,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM payables WHERE movement_id = $1",
        movement_id
    )
    .fetch_optional(db)
    .await
}
