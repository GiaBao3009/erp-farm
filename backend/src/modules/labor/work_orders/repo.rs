use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    Deduction, Pricing, PricingMethod, TaskInput, WorkOrder, WorkOrderFilter, WorkOrderStatus,
};

pub async fn list(
    db: impl PgExecutor<'_>,
    filter: &WorkOrderFilter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<WorkOrder>> {
    sqlx::query_as!(
        WorkOrder,
        r#"SELECT w.id, w.worker_id, k.name AS worker_name, w.task_name, w.plot_id,
                  p.name AS plot_name, h.name AS hill_name, w.start_date, w.end_date,
                  w.pricing_method AS "pricing_method: PricingMethod",
                  w.quantity, w.unit, w.unit_price, w.amount,
                  w.status AS "status: WorkOrderStatus", w.done_at, w.paid_at, w.note,
                  (COALESCE(w.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > w.end_date
                      AS "is_late!",
                  w.deduction, w.deduction_reason, w.amount - w.deduction AS paid_amount
           FROM work_orders w
           JOIN workers k ON k.id = w.worker_id
           JOIN plots p ON p.id = w.plot_id
           JOIN hills h ON h.id = p.hill_id
           WHERE ($1::text IS NULL OR w.status = $1) AND (NOT $2 OR w.amount IS NULL)
           ORDER BY w.start_date DESC, w.id DESC
           LIMIT $3 OFFSET $4"#,
        filter.status as Option<WorkOrderStatus>,
        filter.unpriced,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<WorkOrder>> {
    sqlx::query_as!(
        WorkOrder,
        r#"SELECT w.id, w.worker_id, k.name AS worker_name, w.task_name, w.plot_id,
                  p.name AS plot_name, h.name AS hill_name, w.start_date, w.end_date,
                  w.pricing_method AS "pricing_method: PricingMethod",
                  w.quantity, w.unit, w.unit_price, w.amount,
                  w.status AS "status: WorkOrderStatus", w.done_at, w.paid_at, w.note,
                  (COALESCE(w.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > w.end_date
                      AS "is_late!",
                  w.deduction, w.deduction_reason, w.amount - w.deduction AS paid_amount
           FROM work_orders w
           JOIN workers k ON k.id = w.worker_id
           JOIN plots p ON p.id = w.plot_id
           JOIN hills h ON h.id = p.hill_id
           WHERE w.id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Tên những người khác cùng việc, cùng lô, cùng ngày mà chưa có tiền.
pub async fn list_same_unpriced_names(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        "SELECT k.name
         FROM work_orders this
         JOIN work_orders w ON w.id <> this.id
             AND lower(w.task_name) = lower(this.task_name)
             AND w.plot_id = this.plot_id
             AND w.start_date = this.start_date
             AND w.end_date = this.end_date
         JOIN workers k ON k.id = w.worker_id
         WHERE this.id = $1 AND w.amount IS NULL
         ORDER BY lower(k.name), w.id",
        id
    )
    .fetch_all(db)
    .await
}

/// Như trên nhưng lấy mã việc và khóa dòng để ghi tiền.
pub async fn lock_same_unpriced(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT w.id
         FROM work_orders this
         JOIN work_orders w ON w.id <> this.id
             AND lower(w.task_name) = lower(this.task_name)
             AND w.plot_id = this.plot_id
             AND w.start_date = this.start_date
             AND w.end_date = this.end_date
         WHERE this.id = $1 AND w.amount IS NULL
         ORDER BY w.id
         FOR UPDATE OF w",
        id
    )
    .fetch_all(db)
    .await
}

/// Khóa dòng để không ai sửa hay thanh toán cùng lúc.
pub async fn lock_status(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<WorkOrderStatus>> {
    sqlx::query_scalar!(
        r#"SELECT status AS "status: WorkOrderStatus" FROM work_orders WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
    created_by: Uuid,
    worker_id: Uuid,
    task: &TaskInput,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO work_orders
             (request_id, created_by, worker_id, task_name, plot_id, start_date, end_date, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        request_id,
        created_by,
        worker_id,
        task.task_name,
        task.plot_id,
        task.start_date,
        task.end_date,
        task.note
    )
    .fetch_optional(db)
    .await
}

pub async fn find_id_by_request(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
    created_by: Uuid,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM work_orders WHERE request_id = $1 AND created_by = $2",
        request_id,
        created_by
    )
    .fetch_optional(db)
    .await
}

pub async fn update_task(db: impl PgExecutor<'_>, id: Uuid, task: &TaskInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_orders
         SET task_name = $2, plot_id = $3, start_date = $4, end_date = $5, note = $6,
             updated_at = now()
         WHERE id = $1",
        id,
        task.task_name,
        task.plot_id,
        task.start_date,
        task.end_date,
        task.note
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn update_pricing(
    db: impl PgExecutor<'_>,
    id: Uuid,
    pricing: &Pricing,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_orders
         SET pricing_method = $2, quantity = $3, unit = $4, unit_price = $5, amount = $6,
             updated_at = now()
         WHERE id = $1",
        id,
        pricing.method as PricingMethod,
        pricing.quantity,
        pricing.unit,
        pricing.unit_price,
        pricing.amount
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Đổi trạng thái kèm thời điểm. Quay về chưa xong thì bỏ thời điểm xong.
/// Tiền trừ chỉ khác 0 khi thanh toán.
pub async fn update_status(
    db: impl PgExecutor<'_>,
    id: Uuid,
    status: WorkOrderStatus,
    deduction: &Deduction,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_orders
         SET status = $2,
             done_at = CASE WHEN $2 = 'in_progress' THEN NULL ELSE COALESCE(done_at, now()) END,
             paid_at = CASE WHEN $2 = 'paid' THEN now() END,
             deduction = $3, deduction_reason = $4,
             updated_at = now()
         WHERE id = $1",
        id,
        status as WorkOrderStatus,
        deduction.amount,
        deduction.reason
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM work_orders WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}
