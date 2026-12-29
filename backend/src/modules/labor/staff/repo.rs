use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    DayInput, DayRow, DayStatus, DayWork, PlotOption, Staff, StaffRow, StaffToday, WorkInput,
};
use crate::modules::farm::farm_logs::model::FarmLogKind;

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
        r#"SELECT s.id, s.name, s.position, s.is_active, s.started_on, s.ended_on,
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
pub async fn lock(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Staff>> {
    sqlx::query_as!(
        Staff,
        "SELECT name, position, is_active, started_on, ended_on FROM staff
         WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn insert(db: impl PgExecutor<'_>, staff: &Staff) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO staff (name, position, is_active, started_on, ended_on)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
        staff.name,
        staff.position,
        staff.is_active,
        staff.started_on,
        staff.ended_on
    )
    .fetch_one(db)
    .await
}

pub async fn update(db: impl PgExecutor<'_>, id: Uuid, staff: &Staff) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE staff SET name = $2, position = $3, is_active = $4, started_on = $5,
                ended_on = $6, updated_at = now()
         WHERE id = $1",
        id,
        staff.name,
        staff.position,
        staff.is_active,
        staff.started_on,
        staff.ended_on
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Còn tháng có chấm công mà chưa trả lương.
pub async fn has_unpaid_month(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM staff_days d
               WHERE d.staff_id = $1 AND NOT EXISTS (
                   SELECT 1 FROM staff_payments p
                   WHERE p.staff_id = d.staff_id
                       AND p.month = date_trunc('month', d.work_date)::date
               )
           ) AS "exists!""#,
        id
    )
    .fetch_one(db)
    .await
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

pub async fn list_works(
    db: impl PgExecutor<'_>,
    start: NaiveDate,
    next: NaiveDate,
) -> sqlx::Result<Vec<DayWork>> {
    sqlx::query_as!(
        DayWork,
        r#"SELECT w.id, d.staff_id, d.work_date, p.name AS "plot_name?", h.name AS "hill_name?",
                  w.task_kind AS "kind: FarmLogKind", w.note
           FROM staff_day_works w
           JOIN staff_days d ON d.id = w.staff_day_id
           LEFT JOIN plots p ON p.id = w.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE d.work_date >= $1 AND d.work_date < $2
           ORDER BY w.id"#,
        start,
        next
    )
    .fetch_all(db)
    .await
}

pub async fn list_today(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<StaffToday>> {
    sqlx::query_as!(
        StaffToday,
        r#"SELECT w.id, s.name, w.plot_id, w.task_kind AS "kind: FarmLogKind", w.note
           FROM staff_day_works w
           JOIN staff_days d ON d.id = w.staff_day_id
           JOIN staff s ON s.id = d.staff_id
           WHERE d.work_date = (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date
           ORDER BY lower(s.name), w.id"#
    )
    .fetch_all(db)
    .await
}

pub async fn list_plots(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<PlotOption>> {
    sqlx::query_as!(
        PlotOption,
        "SELECT p.id, p.name, h.name AS hill_name
         FROM plots p
         JOIN hills h ON h.id = p.hill_id
         WHERE p.is_active
         ORDER BY h.name, p.name, p.id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

/// Cùng lô, cùng loại việc trong ngày thì chỉ đổi ghi chú. Trả về `None` khi ngày đó chưa chấm
/// đi làm.
pub async fn save_work(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    created_by: Uuid,
    input: &WorkInput,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO staff_day_works (staff_day_id, plot_id, task_kind, note, created_by)
         SELECT d.id, $3, $4, $5, $6
         FROM staff_days d
         WHERE d.staff_id = $1 AND d.work_date = $2 AND d.status <> 'off'
         ON CONFLICT (staff_day_id, plot_id, task_kind) DO UPDATE SET note = EXCLUDED.note
         RETURNING id",
        staff_id,
        input.date,
        input.plot_id,
        input.kind as FarmLogKind,
        input.note,
        created_by
    )
    .fetch_optional(db)
    .await
}

pub async fn delete_work(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    work_id: Uuid,
) -> sqlx::Result<Option<WorkInput>> {
    sqlx::query_as!(
        WorkInput,
        r#"DELETE FROM staff_day_works w USING staff_days d
         WHERE w.id = $2 AND d.id = w.staff_day_id AND d.staff_id = $1
         RETURNING d.work_date AS date, w.plot_id, w.task_kind AS "kind: FarmLogKind", w.note"#,
        staff_id,
        work_id
    )
    .fetch_optional(db)
    .await
}

/// Chấm lại thành Nghỉ thì bỏ phần ở đồi nào, làm gì.
pub async fn delete_works_of_day(
    db: impl PgExecutor<'_>,
    staff_id: Uuid,
    date: NaiveDate,
) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM staff_day_works w USING staff_days d
         WHERE d.id = w.staff_day_id AND d.staff_id = $1 AND d.work_date = $2",
        staff_id,
        date
    )
    .execute(db)
    .await?;
    Ok(())
}
