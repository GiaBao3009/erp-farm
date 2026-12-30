use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    FarmLogFilter, FarmLogKind, FarmLogRow, JournalWork, LastDone, LastSpray, PlotOption,
    Quarantine, RecentWork, SavedLog, TimelineWork, UsedSupplyRow,
};
use crate::modules::warehouse::stock::model::SupplyUse;

pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

pub async fn list(
    db: impl PgExecutor<'_>,
    today: NaiveDate,
    filter: &FarmLogFilter,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<FarmLogRow>> {
    sqlx::query_as!(
        FarmLogRow,
        r#"SELECT l.id, l.kind AS "kind: FarmLogKind", p.name AS "plot_name?", h.name AS "hill_name?",
                  l.done_on, l.done_on + l.quarantine_days AS quarantine_until,
                  COALESCE(l.cancelled_at IS NULL AND l.done_on + l.quarantine_days > $1, FALSE)
                      AS "is_quarantined!",
                  l.note,
                  ARRAY(
                      SELECT k.name
                      FROM work_orders o
                      JOIN workers k ON k.id = o.worker_id
                      WHERE o.farm_log_id = l.id
                      ORDER BY lower(k.name), k.id
                  ) AS "workers!",
                  u.full_name AS created_by_name,
                  l.cancelled_at IS NOT NULL AS "is_cancelled!"
           FROM farm_logs l
           LEFT JOIN plots p ON p.id = l.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           JOIN users u ON u.id = l.created_by
           WHERE $2::uuid IS NULL OR l.plot_id = $2 OR l.plot_id IS NULL
           ORDER BY l.done_on DESC, l.id DESC
           LIMIT $3 OFFSET $4"#,
        today,
        filter.plot_id,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

/// Vật tư đã dùng của các dòng nhật ký, đọc từ sổ kho.
pub async fn list_used_supplies(
    db: impl PgExecutor<'_>,
    farm_log_ids: &[Uuid],
) -> sqlx::Result<Vec<UsedSupplyRow>> {
    sqlx::query_as!(
        UsedSupplyRow,
        r#"SELECT m.farm_log_id AS "farm_log_id!", s.name, s.unit, m.quantity, s.moa_groups
           FROM stock_movements m
           JOIN supplies s ON s.id = m.supply_id
           WHERE m.farm_log_id = ANY($1)
           ORDER BY lower(s.name), m.id"#,
        farm_log_ids
    )
    .fetch_all(db)
    .await
}

/// Lần gần nhất mỗi đồi có dùng thuốc, theo sổ kho. Việc của tất cả các đồi tính cho từng đồi. Nhật ký đã hủy thì bỏ qua.
pub async fn list_last_sprays(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<LastSpray>> {
    sqlx::query_as!(
        LastSpray,
        r#"SELECT DISTINCT ON (p.id) p.id AS plot_id, l.done_on,
                  ARRAY(
                      SELECT DISTINCT g.moa_group
                      FROM stock_movements m
                      JOIN supplies s ON s.id = m.supply_id
                      CROSS JOIN unnest(s.moa_groups) AS g (moa_group)
                      WHERE m.farm_log_id = l.id
                      ORDER BY g.moa_group
                  ) AS "moa_groups!"
           FROM farm_logs l
           JOIN plots p ON p.id = l.plot_id OR (l.plot_id IS NULL AND p.is_active)
           WHERE l.cancelled_at IS NULL
             AND EXISTS (
                 SELECT 1
                 FROM stock_movements m
                 JOIN supplies s ON s.id = m.supply_id
                 WHERE m.farm_log_id = l.id AND s.category = 'pesticide'
             )
           ORDER BY p.id, l.done_on DESC, l.id DESC"#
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

/// Trả về `None` khi `request_id` đã được ghi trước đó. `request_id` trống thì tự tạo mã.
pub async fn insert(
    db: impl PgExecutor<'_>,
    request_id: Option<Uuid>,
    created_by: Uuid,
    log: &SavedLog,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO farm_logs
             (request_id, created_by, kind, plot_id, done_on, quarantine_days, note)
         VALUES (COALESCE($1, uuidv7()), $2, $3, $4, $5, $6, $7)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        request_id,
        created_by,
        log.kind as FarmLogKind,
        log.plot_id,
        log.done_on,
        log.quarantine_days,
        log.note
    )
    .fetch_optional(db)
    .await
}

pub async fn find_by_request(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
    created_by: Uuid,
) -> sqlx::Result<Option<SavedLog>> {
    sqlx::query_as!(
        SavedLog,
        r#"SELECT kind AS "kind: FarmLogKind", plot_id, done_on, quarantine_days, note
           FROM farm_logs WHERE request_id = $1 AND created_by = $2"#,
        request_id,
        created_by
    )
    .fetch_optional(db)
    .await
}

pub async fn list_uses_by_request(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
) -> sqlx::Result<Vec<SupplyUse>> {
    sqlx::query_as!(
        SupplyUse,
        "SELECT m.supply_id, m.quantity
         FROM stock_movements m
         JOIN farm_logs l ON l.id = m.farm_log_id
         WHERE l.request_id = $1
         ORDER BY m.supply_id",
        request_id
    )
    .fetch_all(db)
    .await
}

/// Trả về `None` khi không có dòng này, `Some(false)` khi đã hủy từ trước.
pub async fn cancel(
    db: impl PgExecutor<'_>,
    id: Uuid,
    cancelled_by: Uuid,
) -> sqlx::Result<Option<bool>> {
    sqlx::query_scalar!(
        r#"WITH cancelled AS (
               UPDATE farm_logs SET cancelled_by = $2, cancelled_at = now()
               WHERE id = $1 AND cancelled_at IS NULL
               RETURNING id
           )
           SELECT EXISTS (SELECT 1 FROM cancelled) AS "is_cancelled_now!"
           FROM farm_logs WHERE id = $1"#,
        id,
        cancelled_by
    )
    .fetch_optional(db)
    .await
}

/// Mỗi loại việc lấy lần gần nhất. Nhật ký đã hủy thì bỏ qua.
pub async fn list_recent(
    db: impl PgExecutor<'_>,
    today: NaiveDate,
) -> sqlx::Result<Vec<RecentWork>> {
    sqlx::query_as!(
        RecentWork,
        r#"SELECT w.kind AS "kind!: FarmLogKind", w.hill_name AS "hill_name?",
                  w.done_on AS "done_on!", w.count_30_days AS "count_30_days!"
           FROM (
               SELECT DISTINCT ON (l.kind) l.kind, h.name AS hill_name, l.done_on,
                      COUNT(*) FILTER (WHERE l.done_on > $1::date - 30)
                          OVER (PARTITION BY l.kind) AS count_30_days
               FROM farm_logs l
               LEFT JOIN plots p ON p.id = l.plot_id
               LEFT JOIN hills h ON h.id = p.hill_id
               WHERE l.cancelled_at IS NULL
               ORDER BY l.kind, l.done_on DESC, l.id DESC
           ) w
           ORDER BY w.done_on DESC, w.kind"#,
        today
    )
    .fetch_all(db)
    .await
}

pub async fn list_timeline(db: impl PgExecutor<'_>, limit: i64) -> sqlx::Result<Vec<TimelineWork>> {
    sqlx::query_as!(
        TimelineWork,
        r#"SELECT l.id, l.kind AS "kind: FarmLogKind", h.name AS "hill_name?", l.done_on, l.note
           FROM farm_logs l
           LEFT JOIN plots p ON p.id = l.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE l.cancelled_at IS NULL
           ORDER BY l.done_on DESC, l.id DESC
           LIMIT $1"#,
        limit
    )
    .fetch_all(db)
    .await
}

pub async fn list_quarantines(
    db: impl PgExecutor<'_>,
    today: NaiveDate,
) -> sqlx::Result<Vec<Quarantine>> {
    sqlx::query_as!(
        Quarantine,
        r#"SELECT h.name AS hill_name, MAX(l.done_on + l.quarantine_days) AS "until!"
           FROM farm_logs l
           JOIN plots p ON p.id = l.plot_id OR (l.plot_id IS NULL AND p.is_active)
           JOIN hills h ON h.id = p.hill_id
           WHERE l.cancelled_at IS NULL AND l.done_on + l.quarantine_days > $1
           GROUP BY h.id
           ORDER BY h.name"#,
        today
    )
    .fetch_all(db)
    .await
}

/// Nhật ký từ ngày `since` cho Hỏi AI, mới nhất đứng đầu. Dòng đã hủy thì bỏ.
pub async fn list_journal(
    db: impl PgExecutor<'_>,
    since: NaiveDate,
) -> sqlx::Result<Vec<JournalWork>> {
    sqlx::query_as!(
        JournalWork,
        r#"SELECT l.done_on, l.kind AS "kind: FarmLogKind", h.name AS "hill_name?",
                  ARRAY(
                      SELECT DISTINCT s.name
                      FROM stock_movements m
                      JOIN supplies s ON s.id = m.supply_id
                      WHERE m.farm_log_id = l.id AND s.category = 'fertilizer'
                      ORDER BY s.name
                  ) AS "fertilizers!",
                  EXISTS (
                      SELECT 1
                      FROM stock_movements m
                      JOIN supplies s ON s.id = m.supply_id
                      WHERE m.farm_log_id = l.id AND s.category = 'pesticide'
                  ) AS "has_medicine!",
                  ARRAY(
                      SELECT DISTINCT g.code
                      FROM stock_movements m
                      JOIN supplies s ON s.id = m.supply_id
                      CROSS JOIN unnest(s.moa_groups) AS g (code)
                      WHERE m.farm_log_id = l.id
                      ORDER BY g.code
                  ) AS "moa_groups!",
                  ARRAY(
                      SELECT DISTINCT g.code
                      FROM stock_movements m
                      JOIN supplies s ON s.id = m.supply_id
                      CROSS JOIN unnest(s.pests) AS g (code)
                      WHERE m.farm_log_id = l.id
                      ORDER BY g.code
                  ) AS "pests!"
           FROM farm_logs l
           LEFT JOIN plots p ON p.id = l.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE l.cancelled_at IS NULL AND l.done_on >= $1
           ORDER BY l.done_on DESC, l.id DESC"#,
        since
    )
    .fetch_all(db)
    .await
}

/// Việc của tất cả các đồi tính cho từng đồi đang canh tác.
pub async fn list_last_done(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<LastDone>> {
    sqlx::query_as!(
        LastDone,
        r#"SELECT h.name AS hill_name, l.kind AS "kind: FarmLogKind", MAX(l.done_on) AS "done_on!"
           FROM farm_logs l
           JOIN plots p ON p.id = l.plot_id OR (l.plot_id IS NULL AND p.is_active)
           JOIN hills h ON h.id = p.hill_id
           WHERE l.cancelled_at IS NULL
           GROUP BY h.name, l.kind
           ORDER BY h.name, MAX(l.done_on) DESC, l.kind"#
    )
    .fetch_all(db)
    .await
}
