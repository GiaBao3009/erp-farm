use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{PayMethod, Payment, Rate, RateRow};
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
