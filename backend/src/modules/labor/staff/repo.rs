use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{DayInput, DayRow, DayStatus, StaffInput, StaffRow};

pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

/// Người đang làm đứng trước. `start` là ngày đầu tháng, `next` là ngày đầu tháng sau.
pub async fn list(
    db: impl PgExecutor<'_>,
    start: NaiveDate,
    next: NaiveDate,
) -> sqlx::Result<Vec<StaffRow>> {
    sqlx::query_as!(
        StaffRow,
        r#"SELECT s.id, s.name, s.position, s.is_active,
                  COALESCE(SUM(CASE d.status WHEN 'full' THEN 1.0 WHEN 'half' THEN 0.5 ELSE 0 END), 0)
                      AS "worked_days!",
                  COUNT(*) FILTER (WHERE d.status = 'off') AS "off_days!",
                  EXISTS (
                      SELECT 1 FROM staff_payments p WHERE p.staff_id = s.id AND p.month = $1
                  ) AS "is_locked!"
           FROM staff s
           LEFT JOIN staff_days d
               ON d.staff_id = s.id AND d.work_date >= $1 AND d.work_date < $2
           GROUP BY s.id
           ORDER BY s.is_active DESC, s.id
           LIMIT 200"#,
        start,
        next
    )
    .fetch_all(db)
    .await
}

pub async fn list_days(
    db: impl PgExecutor<'_>,
    start: NaiveDate,
    next: NaiveDate,
) -> sqlx::Result<Vec<DayRow>> {
    sqlx::query_as!(
        DayRow,
        r#"SELECT staff_id, work_date, status AS "status: DayStatus"
           FROM staff_days WHERE work_date >= $1 AND work_date < $2
           ORDER BY work_date, staff_id"#,
        start,
        next
    )
    .fetch_all(db)
    .await
}

/// Khóa dòng để chấm công và trả lương không chạy cùng lúc.
pub async fn lock(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<StaffInput>> {
    sqlx::query_as!(
        StaffInput,
        "SELECT name, position, is_active FROM staff WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn insert(db: impl PgExecutor<'_>, input: &StaffInput) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO staff (name, position, is_active) VALUES ($1, $2, $3) RETURNING id",
        input.name,
        input.position,
        input.is_active
    )
    .fetch_one(db)
    .await
}

pub async fn update(db: impl PgExecutor<'_>, id: Uuid, input: &StaffInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE staff SET name = $2, position = $3, is_active = $4, updated_at = now()
         WHERE id = $1",
        id,
        input.name,
        input.position,
        input.is_active
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_day(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    date: NaiveDate,
) -> sqlx::Result<Option<DayStatus>> {
    sqlx::query_scalar!(
        r#"SELECT status AS "status: DayStatus" FROM staff_days
           WHERE staff_id = $1 AND work_date = $2"#,
        staff_id,
        date
    )
    .fetch_optional(db)
    .await
}

pub async fn save_day(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    marked_by: Uuid,
    input: DayInput,
) -> sqlx::Result<()> {
    match input.status {
        Some(status) => {
            sqlx::query!(
                "INSERT INTO staff_days (staff_id, work_date, status, marked_by)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (staff_id, work_date) DO UPDATE
                 SET status = EXCLUDED.status, marked_by = EXCLUDED.marked_by, updated_at = now()",
                staff_id,
                input.date,
                status as DayStatus,
                marked_by
            )
            .execute(db)
            .await?
        }
        None => {
            sqlx::query!(
                "DELETE FROM staff_days WHERE staff_id = $1 AND work_date = $2",
                staff_id,
                input.date
            )
            .execute(db)
            .await?
        }
    };
    Ok(())
}
