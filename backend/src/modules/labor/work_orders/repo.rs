use rust_decimal::Decimal;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    Deduction, GroupMember, JobWages, OpenAmount, PaidTotal, Payment, PaymentInput, PlannedSupply,
    Pricing, PricingMethod, TaskInput, WorkOrder, WorkOrderFilter, WorkOrderStatus, WorkerReport,
};
use crate::{
    modules::{farm::farm_logs::model::FarmLogKind, warehouse::stock::model::SupplyUse},
    shared::{money_source::PaidFrom, period::Period, photo::Photo},
};

pub async fn list(
    db: impl PgExecutor<'_>,
    filter: &WorkOrderFilter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<WorkOrder>> {
    sqlx::query_as!(
        WorkOrder,
        r#"SELECT w.id, w.worker_id, k.name AS worker_name, w.task_name,
                  w.task_kind AS "task_kind: FarmLogKind", w.plot_id,
                  p.name AS "plot_name?", h.name AS "hill_name?", w.start_date, w.end_date,
                  w.pricing_method AS "pricing_method: PricingMethod",
                  w.quantity, w.unit, w.unit_price, w.amount,
                  w.status AS "status: WorkOrderStatus", w.done_at, w.paid_at, w.note,
                  (COALESCE(w.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > w.end_date
                      AS "is_late!",
                  w.deduction, w.deduction_reason, w.amount - w.deduction AS paid_amount,
                  t.paid AS "paid_so_far!", w.amount - w.deduction - t.paid AS left_amount
           FROM work_orders w
           JOIN workers k ON k.id = w.worker_id
           LEFT JOIN plots p ON p.id = w.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           CROSS JOIN LATERAL (
               SELECT COALESCE(SUM(amount), 0) AS paid
               FROM work_order_payments WHERE work_order_id = w.id
           ) t
           WHERE ($1::text IS NULL OR w.status = $1) AND (NOT $2 OR w.amount IS NULL)
               AND (NOT $3 OR w.amount IS NOT NULL)
           ORDER BY w.start_date DESC, w.id DESC
           LIMIT $4 OFFSET $5"#,
        filter.status as Option<WorkOrderStatus>,
        filter.unpriced,
        filter.priced,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn job_wages(db: impl PgExecutor<'_>) -> sqlx::Result<JobWages> {
    sqlx::query_as!(
        JobWages,
        r#"SELECT COALESCE(SUM(w.amount - w.deduction - t.paid)
                      FILTER (WHERE w.status = 'done' AND w.amount IS NOT NULL), 0)
                      AS "due_amount!",
                  COUNT(*) FILTER (WHERE w.status = 'done' AND w.amount IS NOT NULL)
                      AS "due_count!",
                  COUNT(*) FILTER (WHERE w.status = 'done' AND w.amount IS NOT NULL
                      AND (w.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > w.end_date)
                      AS "late_count!",
                  COUNT(*) FILTER (WHERE w.amount IS NULL) AS "unpriced_count!",
                  COUNT(*) FILTER (WHERE w.status = 'in_progress' AND w.amount IS NOT NULL)
                      AS "doing_count!"
           FROM work_orders w
           CROSS JOIN LATERAL (
               SELECT COALESCE(SUM(amount), 0) AS paid
               FROM work_order_payments WHERE work_order_id = w.id
           ) t
           WHERE w.status <> 'paid' OR w.amount IS NULL"#
    )
    .fetch_one(db)
    .await
}

pub async fn open_amounts(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<OpenAmount>> {
    sqlx::query_as!(
        OpenAmount,
        r#"SELECT id, amount FROM work_orders
           WHERE status = 'in_progress'
              OR (done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date
                 = (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date"#
    )
    .fetch_all(db)
    .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<WorkOrder>> {
    sqlx::query_as!(
        WorkOrder,
        r#"SELECT w.id, w.worker_id, k.name AS worker_name, w.task_name,
                  w.task_kind AS "task_kind: FarmLogKind", w.plot_id,
                  p.name AS "plot_name?", h.name AS "hill_name?", w.start_date, w.end_date,
                  w.pricing_method AS "pricing_method: PricingMethod",
                  w.quantity, w.unit, w.unit_price, w.amount,
                  w.status AS "status: WorkOrderStatus", w.done_at, w.paid_at, w.note,
                  (COALESCE(w.done_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh')::date > w.end_date
                      AS "is_late!",
                  w.deduction, w.deduction_reason, w.amount - w.deduction AS paid_amount,
                  t.paid AS "paid_so_far!", w.amount - w.deduction - t.paid AS left_amount
           FROM work_orders w
           JOIN workers k ON k.id = w.worker_id
           LEFT JOIN plots p ON p.id = w.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           CROSS JOIN LATERAL (
               SELECT COALESCE(SUM(amount), 0) AS paid
               FROM work_order_payments WHERE work_order_id = w.id
           ) t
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
             AND w.plot_id IS NOT DISTINCT FROM this.plot_id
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
             AND w.plot_id IS NOT DISTINCT FROM this.plot_id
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

/// Những người làm chung một việc, kể cả người này: cùng loại, cùng tên việc, cùng lô, cùng ngày
/// bắt đầu. Không xét ngày kết thúc vì có thể dời hạn cho riêng một người.
/// Khóa theo cùng thứ tự để hai người cuối bấm xong cùng lúc vẫn ghi đúng một dòng nhật ký.
pub async fn lock_group(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Vec<GroupMember>> {
    sqlx::query_as!(
        GroupMember,
        r#"SELECT w.id, w.status AS "status: WorkOrderStatus",
                  (w.done_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS done_on,
                  l.id AS "farm_log_id?"
           FROM work_orders this
           JOIN work_orders w ON w.task_kind = this.task_kind
               AND lower(w.task_name) = lower(this.task_name)
               AND w.plot_id IS NOT DISTINCT FROM this.plot_id
               AND w.start_date = this.start_date
           LEFT JOIN farm_logs l ON l.id = w.farm_log_id AND l.cancelled_at IS NULL
           WHERE this.id = $1
           ORDER BY w.id
           FOR UPDATE OF w"#,
        id
    )
    .fetch_all(db)
    .await
}

pub async fn list_planned(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
) -> sqlx::Result<Vec<PlannedSupply>> {
    sqlx::query_as!(
        PlannedSupply,
        "SELECT p.work_order_id, p.supply_id, s.name, s.unit, p.quantity, s.moa_groups, s.photo_at
         FROM work_order_supplies p
         JOIN supplies s ON s.id = p.supply_id
         WHERE p.work_order_id = ANY($1)
         ORDER BY lower(s.name), s.id",
        ids
    )
    .fetch_all(db)
    .await
}

pub async fn delete_planned(db: impl PgExecutor<'_>, ids: &[Uuid]) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM work_order_supplies WHERE work_order_id = ANY($1)",
        ids
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Mỗi việc trong `ids` giữ một bản giống nhau.
pub async fn insert_planned(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
    planned: &SupplyUse,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO work_order_supplies (work_order_id, supply_id, quantity)
         SELECT id, $2, $3 FROM unnest($1::uuid[]) AS o (id)",
        ids,
        planned.supply_id,
        planned.quantity
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn insert_photo(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    photo: &Photo,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO task_photos (photo, thumbnail, created_by) VALUES ($1, $2, $3) RETURNING id",
        photo.photo,
        photo.thumbnail,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn set_photo(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
    photo_id: Option<Uuid>,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_orders SET photo_id = $2, updated_at = now() WHERE id = ANY($1)",
        ids,
        photo_id
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Ảnh không còn việc nào dùng thì xóa cho nhẹ.
pub async fn delete_unused_photos(db: impl PgExecutor<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "DELETE FROM task_photos p
         WHERE NOT EXISTS (SELECT 1 FROM work_orders o WHERE o.photo_id = p.id)"
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_photo(
    db: impl PgExecutor<'_>,
    id: Uuid,
    is_small: bool,
) -> sqlx::Result<Option<Vec<u8>>> {
    sqlx::query_scalar!(
        r#"SELECT CASE WHEN $2 THEN thumbnail ELSE photo END AS "photo!"
           FROM task_photos WHERE id = $1"#,
        id,
        is_small
    )
    .fetch_optional(db)
    .await
}

pub async fn set_farm_log(
    db: impl PgExecutor<'_>,
    ids: &[Uuid],
    farm_log_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE work_orders SET farm_log_id = $2, updated_at = now() WHERE id = ANY($1)",
        ids,
        farm_log_id
    )
    .execute(db)
    .await?;
    Ok(())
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
             (request_id, created_by, worker_id, task_name, task_kind, plot_id, start_date,
              end_date, note)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        request_id,
        created_by,
        worker_id,
        task.task_name,
        task.task_kind as FarmLogKind,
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
         SET task_name = $2, task_kind = $3, plot_id = $4, start_date = $5, end_date = $6,
             note = $7, updated_at = now()
         WHERE id = $1",
        id,
        task.task_name,
        task.task_kind as FarmLogKind,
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

pub async fn list_payments(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Vec<Payment>> {
    sqlx::query_as!(
        Payment,
        r#"SELECT id, work_order_id, paid_on, amount, note,
                  paid_from AS "paid_from: PaidFrom", payer
           FROM work_order_payments WHERE work_order_id = $1
           ORDER BY paid_on, id"#,
        id
    )
    .fetch_all(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert_payment(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    work_order_id: Uuid,
    input: &PaymentInput,
) -> sqlx::Result<Option<Payment>> {
    sqlx::query_as!(
        Payment,
        r#"INSERT INTO work_order_payments
               (request_id, work_order_id, paid_on, amount, note, paid_from, payer, created_by)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           ON CONFLICT (request_id) DO NOTHING
           RETURNING id, work_order_id, paid_on, amount, note,
                     paid_from AS "paid_from: PaidFrom", payer"#,
        input.request_id,
        work_order_id,
        input.paid_on,
        input.amount,
        input.note,
        input.paid_from as PaidFrom,
        input.payer,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Lần gửi trước với cùng mã có đúng nội dung này không.
pub async fn is_payment_saved(
    db: impl PgExecutor<'_>,
    work_order_id: Uuid,
    input: &PaymentInput,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM work_order_payments
               WHERE request_id = $1 AND work_order_id = $2 AND paid_on = $3 AND amount = $4
                 AND note = $5 AND paid_from = $6 AND payer = $7
           ) AS "exists!""#,
        input.request_id,
        work_order_id,
        input.paid_on,
        input.amount,
        input.note,
        input.paid_from as PaidFrom,
        input.payer
    )
    .fetch_one(db)
    .await
}

/// Lần trả cuối lúc bấm Thanh toán, ngày trả là hôm nay theo giờ Việt Nam.
pub async fn insert_last_payment(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    work_order_id: Uuid,
    amount: Decimal,
    (paid_from, payer): (PaidFrom, &str),
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO work_order_payments
             (work_order_id, paid_on, amount, paid_from, payer, created_by)
         VALUES ($1, (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, $2, $3, $4, $5)",
        work_order_id,
        amount,
        paid_from as PaidFrom,
        payer,
        created_by
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn delete_payment(
    db: impl PgExecutor<'_>,
    work_order_id: Uuid,
    payment_id: Uuid,
) -> sqlx::Result<Option<Payment>> {
    sqlx::query_as!(
        Payment,
        r#"DELETE FROM work_order_payments WHERE id = $1 AND work_order_id = $2
           RETURNING id, work_order_id, paid_on, amount, note,
                     paid_from AS "paid_from: PaidFrom", payer"#,
        payment_id,
        work_order_id
    )
    .fetch_optional(db)
    .await
}

/// Cộng các lần trả theo ngày trả, kể cả ứng trước. Đếm số việc có trả tiền.
pub async fn paid_total(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<PaidTotal> {
    sqlx::query_as!(
        PaidTotal,
        r#"SELECT COALESCE(SUM(amount), 0) AS "amount!",
                  COUNT(DISTINCT work_order_id) AS "count!"
           FROM work_order_payments WHERE paid_on BETWEEN $1 AND $2"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}

/// Mỗi thợ một dòng. Thợ không có việc xong, tiền trả hay tiền nợ thì không hiện.
/// Tiền trừ chỉ có lúc thanh toán, nên trước đó tiền còn nợ chưa bớt số trừ.
pub async fn list_worker_reports(
    db: impl PgExecutor<'_>,
    period: Period,
) -> sqlx::Result<Vec<WorkerReport>> {
    sqlx::query_as!(
        WorkerReport,
        r#"WITH bounds AS (
               SELECT $1::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AS start_at,
                      ($2::date + 1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh' AS end_at
           ), paid AS (
               SELECT work_order_id, SUM(amount) AS until_end,
                      SUM(amount) FILTER (WHERE paid_on >= $1) AS in_period
               FROM work_order_payments WHERE paid_on <= $2
               GROUP BY work_order_id
           ), jobs AS (
               SELECT o.worker_id, o.amount, p.in_period, COALESCE(p.until_end, 0) AS until_end,
                      COALESCE(o.done_at < b.end_at, false) AS is_finished,
                      COALESCE(o.done_at >= b.start_at AND o.done_at < b.end_at, false) AS is_done,
                      o.paid_at IS NULL OR o.paid_at >= b.end_at AS is_open
               FROM work_orders o
               CROSS JOIN bounds b
               LEFT JOIN paid p ON p.work_order_id = o.id
           ), flags AS (
               SELECT *, is_finished AND is_open AND (amount IS NULL OR amount > until_end)
                             AS is_unpaid
               FROM jobs
           )
           SELECT f.worker_id, k.name AS worker_name,
                  COUNT(*) FILTER (WHERE f.is_done) AS "done_count!",
                  COALESCE(SUM(f.amount) FILTER (WHERE f.is_done), 0) AS "done_amount!",
                  COALESCE(SUM(f.in_period), 0) AS "paid_amount!",
                  COALESCE(SUM(f.amount - f.until_end) FILTER (WHERE f.is_unpaid), 0)
                      AS "unpaid_amount!",
                  COALESCE(SUM(f.until_end) FILTER (WHERE NOT f.is_finished), 0)
                      AS "advance_amount!",
                  COUNT(*) FILTER (WHERE f.is_unpaid AND f.amount IS NULL) AS "unpriced_count!",
                  BOOL_OR(f.is_unpaid) AS "is_unpaid!"
           FROM flags f
           JOIN workers k ON k.id = f.worker_id
           WHERE f.is_done OR f.in_period > 0 OR f.is_unpaid
              OR (NOT f.is_finished AND f.until_end > 0)
           GROUP BY f.worker_id, k.name
           ORDER BY lower(k.name), f.worker_id
           LIMIT 2000"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}
