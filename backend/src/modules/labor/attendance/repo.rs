use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    Assignment, Attendance, Coworker, PlotOption, RecentTask, TimeInput, Worker, WorkerInput,
    WorkerOption,
};
use crate::modules::{
    farm::farm_logs::model::FarmLogKind, labor::work_orders::model::WorkOrderStatus,
};

/// Người có mặt trong danh sách của một ngày:
/// - việc còn trong hạn và chưa xong trước ngày đó: tự có mặt mỗi ngày
/// - việc trễ hạn chưa xong: chỉ hiện ở ngày hôm nay
/// - ai đã được điểm danh ngày đó
/// - việc xong đúng ngày đó
///
/// `date` trống là mọi việc chưa xong (kể cả việc hẹn ngày sau) và việc xong hôm nay.
pub async fn list_assignments(
    db: impl PgExecutor<'_>,
    date: Option<NaiveDate>,
) -> sqlx::Result<Vec<Assignment>> {
    sqlx::query_as!(
        Assignment,
        r#"SELECT o.id, w.name AS worker_name, o.task_name,
                  o.task_kind AS "task_kind: FarmLogKind", o.plot_id, p.name AS "plot_name?",
                  h.name AS "hill_name?", o.start_date, o.end_date,
                  o.status AS "status: WorkOrderStatus",
                  (COALESCE(o.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > o.end_date
                      AS "is_late!",
                  (SELECT MIN(a.work_date) FROM attendances a WHERE a.work_order_id = o.id)
                      AS started_on,
                  o.note, o.photo_id
           FROM work_orders o
           JOIN workers w ON w.id = o.worker_id
           LEFT JOIN plots p ON p.id = o.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE ($1::date IS NULL
                   AND (o.status = 'in_progress'
                        OR (o.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date
                            = (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date))
              OR (o.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date = $1
              OR ($1 BETWEEN o.start_date AND o.end_date
                   AND (o.done_at IS NULL
                        OR (o.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date >= $1))
              OR (o.status = 'in_progress' AND o.end_date < $1
                   AND $1 = (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date)
              OR EXISTS (
                   SELECT 1 FROM attendances a WHERE a.work_order_id = o.id AND a.work_date = $1
              )
           ORDER BY lower(o.task_name), h.name, p.name, lower(w.name), o.id
           LIMIT 1000"#,
        date as Option<NaiveDate>
    )
    .fetch_all(db)
    .await
}

pub async fn find_assignment(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<Assignment>> {
    sqlx::query_as!(
        Assignment,
        r#"SELECT o.id, w.name AS worker_name, o.task_name,
                  o.task_kind AS "task_kind: FarmLogKind", o.plot_id, p.name AS "plot_name?",
                  h.name AS "hill_name?", o.start_date, o.end_date,
                  o.status AS "status: WorkOrderStatus",
                  (COALESCE(o.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > o.end_date
                      AS "is_late!",
                  (SELECT MIN(a.work_date) FROM attendances a WHERE a.work_order_id = o.id)
                      AS started_on,
                  o.note, o.photo_id
           FROM work_orders o
           JOIN workers w ON w.id = o.worker_id
           LEFT JOIN plots p ON p.id = o.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE o.id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Kèm việc đang làm dở của từng người, để tổ trưởng khỏi ghi trùng.
pub async fn list_worker_options(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<WorkerOption>> {
    sqlx::query_as!(
        WorkerOption,
        r#"SELECT w.id, w.name, current.task_name AS "current_task?"
           FROM workers w
           LEFT JOIN LATERAL (
               SELECT o.task_name FROM work_orders o
               WHERE o.worker_id = w.id AND o.status = 'in_progress'
               ORDER BY o.start_date DESC, o.id DESC
               LIMIT 1
           ) current ON TRUE
           WHERE w.is_active
           ORDER BY lower(w.name), w.id
           LIMIT 2000"#
    )
    .fetch_all(db)
    .await
}

pub async fn list_plot_options(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<PlotOption>> {
    sqlx::query_as!(
        PlotOption,
        "SELECT p.id, p.name, p.hill_id, h.name AS hill_name, p.is_active
         FROM plots p
         JOIN hills h ON h.id = p.hill_id
         ORDER BY h.name, p.name, p.id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

/// Mỗi tên việc một lần, mới nhất trước.
pub async fn list_recent_tasks(
    db: impl PgExecutor<'_>,
    limit: i64,
) -> sqlx::Result<Vec<RecentTask>> {
    sqlx::query_as!(
        RecentTask,
        r#"SELECT task_name AS "name!", task_kind AS "kind!: FarmLogKind"
           FROM (
               SELECT DISTINCT ON (lower(task_name)) task_name, task_kind, created_at, id
               FROM work_orders
               ORDER BY lower(task_name), created_at DESC, id DESC
           ) latest
           ORDER BY created_at DESC, id DESC
           LIMIT $1"#,
        limit
    )
    .fetch_all(db)
    .await
}

pub async fn list_entries(
    db: impl PgExecutor<'_>,
    date: NaiveDate,
) -> sqlx::Result<Vec<Attendance>> {
    sqlx::query_as!(
        Attendance,
        r#"SELECT id, work_order_id, work_date, check_in_at, check_out_at,
                  time_edited_by IS NOT NULL AS "is_time_edited!", created_by
           FROM attendances
           WHERE work_date = $1
           ORDER BY check_in_at, id"#,
        date
    )
    .fetch_all(db)
    .await
}

pub async fn find_entry(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Attendance>> {
    sqlx::query_as!(
        Attendance,
        r#"SELECT id, work_order_id, work_date, check_in_at, check_out_at,
                  time_edited_by IS NOT NULL AS "is_time_edited!", created_by
           FROM attendances
           WHERE id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Đọc và khóa các dòng, luôn theo cùng thứ tự để hai người bấm cùng lúc không chặn nhau.
pub async fn lock_entries(db: impl PgExecutor<'_>, ids: &[Uuid]) -> sqlx::Result<Vec<Attendance>> {
    sqlx::query_as!(
        Attendance,
        r#"SELECT id, work_order_id, work_date, check_in_at, check_out_at,
                  time_edited_by IS NOT NULL AS "is_time_edited!", created_by
           FROM attendances
           WHERE id = ANY($1)
           ORDER BY id
           FOR UPDATE"#,
        ids
    )
    .fetch_all(db)
    .await
}

pub struct NewAttendance {
    pub id: Uuid,
    pub work_order_id: Uuid,
    pub work_date: NaiveDate,
    pub check_in_at: DateTime<Utc>,
    pub check_out_at: Option<DateTime<Utc>>,
    pub time_edited_by: Option<Uuid>,
    pub created_by: Uuid,
}

/// Trả về `false` khi `id` đã được ghi trước đó.
pub async fn insert_entry(db: impl PgExecutor<'_>, entry: &NewAttendance) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "INSERT INTO attendances
             (id, work_order_id, work_date, check_in_at, check_out_at, time_edited_by, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (id) DO NOTHING",
        entry.id,
        entry.work_order_id,
        entry.work_date,
        entry.check_in_at,
        entry.check_out_at,
        entry.time_edited_by,
        entry.created_by
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn set_check_out(
    db: impl PgExecutor<'_>,
    id: Uuid,
    check_out_at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE attendances SET check_out_at = $2, updated_at = now() WHERE id = $1",
        id,
        check_out_at
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn update_entry(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &TimeInput,
    edited_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE attendances
         SET check_in_at = $2, check_out_at = $3, time_edited_by = $4, updated_at = now()
         WHERE id = $1",
        id,
        input.check_in_at,
        input.check_out_at,
        edited_by
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Khóa mọi lượt vào làm của một việc.
pub async fn lock_entries_of(
    db: impl PgExecutor<'_>,
    work_order_id: Uuid,
) -> sqlx::Result<Vec<Attendance>> {
    sqlx::query_as!(
        Attendance,
        r#"SELECT id, work_order_id, work_date, check_in_at, check_out_at,
                  time_edited_by IS NOT NULL AS "is_time_edited!", created_by
           FROM attendances
           WHERE work_order_id = $1
           ORDER BY id
           FOR UPDATE"#,
        work_order_id
    )
    .fetch_all(db)
    .await
}

pub async fn delete_entry(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM attendances WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn list_workers(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Worker>> {
    sqlx::query_as!(
        Worker,
        "SELECT id, name, is_active FROM workers
         ORDER BY is_active DESC, lower(name), id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

pub async fn lock_worker(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Worker>> {
    sqlx::query_as!(
        Worker,
        "SELECT id, name, is_active FROM workers WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

/// Không phân biệt chữ hoa, chữ thường.
pub async fn lock_worker_by_name(
    db: impl PgExecutor<'_>,
    name: &str,
) -> sqlx::Result<Option<Worker>> {
    sqlx::query_as!(
        Worker,
        "SELECT id, name, is_active FROM workers
         WHERE lower(name) = lower(normalize($1, NFC)) FOR UPDATE",
        name
    )
    .fetch_optional(db)
    .await
}

/// Hai người cùng thêm một tên một lúc thì người sau nhận lại thợ người trước vừa tạo.
pub async fn insert_worker(
    db: impl PgExecutor<'_>,
    name: &str,
    created_by: Uuid,
) -> sqlx::Result<Worker> {
    sqlx::query_as!(
        Worker,
        "INSERT INTO workers (name, created_by) VALUES (normalize($1, NFC), $2)
         ON CONFLICT (lower(name)) DO UPDATE SET is_active = TRUE
         RETURNING id, name, is_active",
        name,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn update_worker(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &WorkerInput,
) -> sqlx::Result<Worker> {
    sqlx::query_as!(
        Worker,
        "UPDATE workers SET name = normalize($2, NFC), is_active = $3, updated_at = now()
         WHERE id = $1
         RETURNING id, name, is_active",
        id,
        input.name,
        input.is_active
    )
    .fetch_one(db)
    .await
}

/// Cùng loại, cùng tên việc, cùng đồi, cùng ngày bắt đầu: giống `lock_group` của việc khoán.
pub async fn list_coworkers(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Vec<Coworker>> {
    sqlx::query_as!(
        Coworker,
        "SELECT DISTINCT p.id, p.name
         FROM work_orders this
         JOIN work_orders w ON w.task_kind = this.task_kind
             AND lower(w.task_name) = lower(this.task_name)
             AND w.plot_id IS NOT DISTINCT FROM this.plot_id
             AND w.start_date = this.start_date
         JOIN workers p ON p.id = w.worker_id
         WHERE this.id = $1
         ORDER BY p.name, p.id",
        id
    )
    .fetch_all(db)
    .await
}
