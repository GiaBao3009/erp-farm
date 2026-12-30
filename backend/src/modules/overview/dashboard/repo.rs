use chrono::NaiveDate;
use sqlx::PgExecutor;

use super::model::{HillSummary, PayrollSummary};

pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

pub async fn list_hills(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<HillSummary>> {
    sqlx::query_as!(
        HillSummary,
        r#"SELECT h.id, h.name, h.map_number,
                  COUNT(p.id) FILTER (WHERE p.is_active) AS "active_plot_count!"
           FROM hills h
           LEFT JOIN plots p ON p.hill_id = h.id
           GROUP BY h.id
           ORDER BY h.map_number NULLS LAST, h.name, h.id
           LIMIT 200"#
    )
    .fetch_all(db)
    .await
}

pub async fn count_people(db: impl PgExecutor<'_>, date: NaiveDate) -> sqlx::Result<i64> {
    sqlx::query_scalar!(
        r#"SELECT (SELECT COUNT(DISTINCT o.worker_id)
                   FROM work_orders o
                   WHERE o.status = 'in_progress'
                     AND EXISTS (SELECT 1 FROM attendances a WHERE a.work_order_id = o.id))
                + (SELECT COUNT(*) FROM staff_days
                   WHERE work_date = $1 AND status IN ('full', 'half')) AS "count!""#,
        date
    )
    .fetch_one(db)
    .await
}

pub async fn count_payroll(db: impl PgExecutor<'_>) -> sqlx::Result<PayrollSummary> {
    sqlx::query_as!(
        PayrollSummary,
        r#"SELECT COUNT(*) FILTER (WHERE amount IS NULL) AS "unpriced_count!",
                  COUNT(*) FILTER (WHERE status = 'done') AS "unpaid_count!"
           FROM work_orders"#
    )
    .fetch_one(db)
    .await
}
