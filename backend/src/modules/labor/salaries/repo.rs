use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{PayMethod, Payment, Rate, RateRow, UnratedStaff};
use crate::{
    modules::labor::work_orders::model::PaidTotal,
    shared::{money_source::PaidFrom, period::Period},
};

pub async fn list_rates(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<RateRow>> {
    sqlx::query_as!(
        RateRow,
        r#"SELECT staff_id, pay_method AS "pay_method: PayMethod", pay_rate
           FROM staff_pay_rates ORDER BY staff_id"#
    )
    .fetch_all(db)
    .await
}

pub async fn find_rate(db: impl PgExecutor<'_>, staff_id: Uuid) -> sqlx::Result<Option<Rate>> {
    sqlx::query_as!(
        Rate,
        r#"SELECT pay_method AS "pay_method: PayMethod", pay_rate
           FROM staff_pay_rates WHERE staff_id = $1"#,
        staff_id
    )
    .fetch_optional(db)
    .await
}

pub async fn save_rate(db: impl PgExecutor<'_>, staff_id: Uuid, rate: Rate) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO staff_pay_rates (staff_id, pay_method, pay_rate) VALUES ($1, $2, $3)
         ON CONFLICT (staff_id) DO UPDATE
         SET pay_method = EXCLUDED.pay_method, pay_rate = EXCLUDED.pay_rate, updated_at = now()",
        staff_id,
        rate.pay_method as PayMethod,
        rate.pay_rate
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn list_payments(
    db: impl PgExecutor<'_>,
    month: NaiveDate,
) -> sqlx::Result<Vec<Payment>> {
    sqlx::query_as!(
        Payment,
        r#"SELECT staff_id, month, pay_method AS "pay_method: PayMethod", pay_rate, worked_days,
                  amount, paid_on, paid_from AS "paid_from: PaidFrom", payer
           FROM staff_payments WHERE month = $1 ORDER BY staff_id"#,
        month
    )
    .fetch_all(db)
    .await
}

pub async fn is_paid(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    month: NaiveDate,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM staff_payments WHERE staff_id = $1 AND month = $2
           ) AS "exists!""#,
        staff_id,
        month
    )
    .fetch_one(db)
    .await
}

pub async fn insert_payment(
    db: impl PgExecutor<'_>,
    paid_by: Uuid,
    payment: &Payment,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO staff_payments
             (staff_id, month, pay_method, pay_rate, worked_days, amount, paid_on, paid_by,
              paid_from, payer)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        payment.staff_id,
        payment.month,
        payment.pay_method as PayMethod,
        payment.pay_rate,
        payment.worked_days,
        payment.amount,
        payment.paid_on,
        paid_by,
        payment.paid_from as PaidFrom,
        payment.payer
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_payment(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    month: NaiveDate,
) -> sqlx::Result<Option<Payment>> {
    sqlx::query_as!(
        Payment,
        r#"DELETE FROM staff_payments WHERE staff_id = $1 AND month = $2
           RETURNING staff_id, month, pay_method AS "pay_method: PayMethod", pay_rate,
                     worked_days, amount, paid_on, paid_from AS "paid_from: PaidFrom",
                     payer"#,
        staff_id,
        month
    )
    .fetch_optional(db)
    .await
}

/// Các tháng có chấm công mà chưa trả lương.
pub async fn list_unpaid_months(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<(Uuid, NaiveDate)>> {
    let rows = sqlx::query!(
        r#"SELECT DISTINCT d.staff_id, date_trunc('month', d.work_date)::date AS "month!"
           FROM staff_days d
           WHERE NOT EXISTS (
               SELECT 1 FROM staff_payments p
               WHERE p.staff_id = d.staff_id
                   AND p.month = date_trunc('month', d.work_date)::date
           )
           ORDER BY 2, 1
           LIMIT 500"#
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.staff_id, row.month))
        .collect())
}

/// Các tháng đã trả lương, trả sau đứng trước.
pub async fn list_paid_months(
    db: impl PgExecutor<'_>,
    limit: i64,
) -> sqlx::Result<Vec<(Uuid, NaiveDate)>> {
    let rows = sqlx::query!(
        "SELECT staff_id, month FROM staff_payments ORDER BY paid_on DESC, id DESC LIMIT $1",
        limit
    )
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.staff_id, row.month))
        .collect())
}

pub async fn list_unrated(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<UnratedStaff>> {
    sqlx::query_as!(
        UnratedStaff,
        "SELECT s.id AS staff_id, s.name, s.position FROM staff s
         WHERE s.is_active
             AND NOT EXISTS (SELECT 1 FROM staff_pay_rates r WHERE r.staff_id = s.id)
         ORDER BY s.id
         LIMIT 200"
    )
    .fetch_all(db)
    .await
}

pub async fn paid_total(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<PaidTotal> {
    sqlx::query_as!(
        PaidTotal,
        r#"SELECT COALESCE(SUM(amount), 0) AS "amount!", COUNT(*) AS "count!"
           FROM staff_payments WHERE paid_on BETWEEN $1 AND $2"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}
