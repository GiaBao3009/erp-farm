use chrono::NaiveDate;
use sqlx::PgExecutor;

use super::model::{DailyCount, HillSummary, PayrollSummary};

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

/// Đủ mọi ngày trong khoảng, ngày không ai vào làm thì là 0.
pub async fn list_daily_counts(
    db: impl PgExecutor<'_>,
    from: NaiveDate,
    to: NaiveDate,
) -> sqlx::Result<Vec<DailyCount>> {
    sqlx::query_as!(
        DailyCount,
        r#"SELECT d.date::date AS "date!", COUNT(DISTINCT o.worker_id) AS "worker_count!"
           FROM generate_series($1::date::timestamp, $2::date::timestamp, '1 day') AS d (date)
           LEFT JOIN attendances a ON a.work_date = d.date::date
           LEFT JOIN work_orders o ON o.id = a.work_order_id
           GROUP BY d.date
           ORDER BY d.date"#,
        from,
        to
    )
    .fetch_all(db)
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
