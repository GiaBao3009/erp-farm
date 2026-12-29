use chrono::NaiveDate;
use sqlx::{PgExecutor, types::Json};

use super::model::{Advice, OpenWork};

pub async fn find_weekly(
    db: impl PgExecutor<'_>,
    week_start: NaiveDate,
) -> sqlx::Result<Option<Advice>> {
    let answer = sqlx::query_scalar!(
        r#"SELECT answer AS "answer: Json<Advice>"
           FROM guide_weekly_advices WHERE week_start = $1"#,
        week_start
    )
    .fetch_optional(db)
    .await?;
    Ok(answer.map(|Json(advice)| advice))
}

/// Tuần này đã có rồi thì giữ bản đầu.
pub async fn save_weekly(
    db: impl PgExecutor<'_>,
    week_start: NaiveDate,
    advice: &Advice,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO guide_weekly_advices (week_start, answer) VALUES ($1, $2)
         ON CONFLICT (week_start) DO NOTHING",
        week_start,
        Json(advice) as _
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Nhiều người làm chung một việc thì chỉ lấy một dòng.
pub async fn list_open_works(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<OpenWork>> {
    sqlx::query_as!(
        OpenWork,
        r#"SELECT DISTINCT o.task_name, h.name AS "hill_name?", o.start_date, o.end_date
           FROM work_orders o
           LEFT JOIN plots p ON p.id = o.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE o.status = 'in_progress'
           ORDER BY o.end_date, o.task_name
           LIMIT 100"#
    )
    .fetch_all(db)
    .await
}
