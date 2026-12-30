use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    BoughtSupply, BoughtTotal, DayCounts, MoaIngredient, Movement, MovementKind, MovementRecord,
    PlotOption, Supply, SupplyCategory, SupplyInput, SupplyValue, UsedRow,
};
use crate::shared::{money_source::PaidFrom, period::Period};

pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

pub async fn list_supplies(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Supply>> {
    sqlx::query_as!(
        Supply,
        r#"SELECT id, name, category AS "category: SupplyCategory", unit, min_quantity,
                  quarantine_days, is_active, quantity, active_ingredients, pests, moa_groups,
                  photo_at
           FROM supplies
           ORDER BY is_active DESC, lower(name), id
           LIMIT 2000"#
    )
    .fetch_all(db)
    .await
}

/// Công thức Hy chốt ngày 28/12/2026, nhập trước xuất trước: hàng cũ coi như dùng trước, nên số
/// còn lại thuộc về những lần nhập mới nhất. Lấy lần lượt từ lần nhập mới nhất cho đủ số còn lại,
/// phần lấy của mỗi lần nhân với giá của lần đó. Mỗi vật tư làm tròn tới 1 đồng, từ 0,5 thì lên.
/// Phiếu đã hủy thì bỏ qua.
pub async fn list_values(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<SupplyValue>> {
    sqlx::query_as!(
        SupplyValue,
        r#"WITH receipts AS (
               SELECT m.supply_id, m.quantity, m.unit_price,
                      COALESCE(SUM(m.quantity) OVER (
                          PARTITION BY m.supply_id
                          ORDER BY m.moved_on DESC, m.id DESC
                          ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING
                      ), 0) AS newer_quantity
               FROM stock_movements m
               WHERE m.kind = 'receipt'
                 AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)
           )
           SELECT r.supply_id,
                  ROUND(SUM(LEAST(r.quantity, s.quantity - r.newer_quantity) * r.unit_price))
                      AS value,
                  BOOL_OR(r.unit_price IS NULL) AS "has_unpriced!"
           FROM receipts r
           JOIN supplies s ON s.id = r.supply_id
           WHERE s.quantity > r.newer_quantity
           GROUP BY r.supply_id"#
    )
    .fetch_all(db)
    .await
}

/// Số phiếu nhập, xuất của một ngày, không kể phiếu đã hủy.
pub async fn count_on(db: impl PgExecutor<'_>, date: NaiveDate) -> sqlx::Result<DayCounts> {
    sqlx::query_as!(
        DayCounts,
        r#"SELECT COUNT(*) FILTER (WHERE m.kind = 'receipt') AS "receipts!",
                  COUNT(*) FILTER (WHERE m.kind = 'issue') AS "issues!"
           FROM stock_movements m
           WHERE m.moved_on = $1
             AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)"#,
        date
    )
    .fetch_one(db)
    .await
}

pub async fn insert_supply(db: impl PgExecutor<'_>, input: &SupplyInput) -> sqlx::Result<Supply> {
    sqlx::query_as!(
        Supply,
        r#"INSERT INTO supplies (name, category, unit, min_quantity, is_active, quarantine_days,
                                 active_ingredients, pests, moa_groups)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
           RETURNING id, name, category AS "category: SupplyCategory", unit, min_quantity,
                     quarantine_days, is_active, quantity, active_ingredients, pests,
                     moa_groups, photo_at"#,
        input.name,
        input.category as SupplyCategory,
        input.unit,
        input.min_quantity,
        input.is_active,
        input.quarantine_days,
        input.active_ingredients,
        &input.pests,
        &input.moa_groups
    )
    .fetch_one(db)
    .await
}

pub async fn lock_supply(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Supply>> {
    sqlx::query_as!(
        Supply,
        r#"SELECT id, name, category AS "category: SupplyCategory", unit, min_quantity,
                  quarantine_days, is_active, quantity, active_ingredients, pests, moa_groups,
                  photo_at
           FROM supplies WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub struct SupplyUnit {
    pub id: Uuid,
    pub unit: String,
}

/// Không phân biệt chữ hoa, chữ thường.
pub async fn find_by_name(db: impl PgExecutor<'_>, name: &str) -> sqlx::Result<Option<SupplyUnit>> {
    sqlx::query_as!(
        SupplyUnit,
        "SELECT id, unit FROM supplies WHERE lower(name) = lower($1)",
        name
    )
    .fetch_optional(db)
    .await
}

pub async fn has_movements(db: impl PgExecutor<'_>, supply_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM stock_movements WHERE supply_id = $1) AS "exists!""#,
        supply_id
    )
    .fetch_one(db)
    .await
}

pub async fn update_supply(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &SupplyInput,
) -> sqlx::Result<Supply> {
    sqlx::query_as!(
        Supply,
        r#"UPDATE supplies
           SET name = $2, category = $3, unit = $4, min_quantity = $5, is_active = $6,
               quarantine_days = $7, active_ingredients = $8, pests = $9, moa_groups = $10,
               updated_at = now()
           WHERE id = $1
           RETURNING id, name, category AS "category: SupplyCategory", unit, min_quantity,
                     quarantine_days, is_active, quantity, active_ingredients, pests,
                     moa_groups, photo_at"#,
        id,
        input.name,
        input.category as SupplyCategory,
        input.unit,
        input.min_quantity,
        input.is_active,
        input.quarantine_days,
        input.active_ingredients,
        &input.pests,
        &input.moa_groups
    )
    .fetch_one(db)
    .await
}

/// `photo` trống là bỏ ảnh. Trả về lúc đổi ảnh.
pub async fn set_photo(
    db: impl PgExecutor<'_>,
    id: Uuid,
    photo: Option<&[u8]>,
) -> sqlx::Result<Option<DateTime<Utc>>> {
    sqlx::query_scalar!(
        "UPDATE supplies
         SET photo = $2, photo_at = CASE WHEN $2::bytea IS NOT NULL THEN now() END
         WHERE id = $1
         RETURNING photo_at",
        id,
        photo
    )
    .fetch_one(db)
    .await
}

pub async fn find_photo(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Vec<u8>>> {
    let photo = sqlx::query_scalar!("SELECT photo FROM supplies WHERE id = $1", id)
        .fetch_optional(db)
        .await?;
    Ok(photo.flatten())
}

pub async fn list_moa_ingredients(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<MoaIngredient>> {
    sqlx::query_as!(
        MoaIngredient,
        "SELECT name, moa_group FROM moa_ingredients ORDER BY name LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

pub async fn delete_supply(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM supplies WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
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

/// `change` âm là bớt đi.
pub async fn change_quantity(
    db: impl PgExecutor<'_>,
    supply_id: Uuid,
    change: Decimal,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE supplies SET quantity = quantity + $2, updated_at = now() WHERE id = $1",
        supply_id,
        change
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert_movement(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
    created_by: Uuid,
    movement: &MovementRecord,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO stock_movements
             (request_id, supply_id, kind, quantity, unit_price, moved_on, plot_id, note, created_by,
              paid_from, payer)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        request_id,
        movement.supply_id,
        movement.kind as MovementKind,
        movement.quantity,
        movement.unit_price,
        movement.moved_on,
        movement.plot_id,
        movement.note,
        created_by,
        movement.paid_from as PaidFrom,
        movement.payer
    )
    .fetch_optional(db)
    .await
}

pub async fn find_by_request(
    db: impl PgExecutor<'_>,
    request_id: Uuid,
    created_by: Uuid,
) -> sqlx::Result<Option<MovementRecord>> {
    sqlx::query_as!(
        MovementRecord,
        r#"SELECT supply_id, kind AS "kind: MovementKind", quantity, unit_price, moved_on,
                  plot_id, note, paid_from AS "paid_from: PaidFrom", payer
           FROM stock_movements WHERE request_id = $1 AND created_by = $2"#,
        request_id,
        created_by
    )
    .fetch_optional(db)
    .await
}

pub async fn find_movement(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<MovementRecord>> {
    sqlx::query_as!(
        MovementRecord,
        r#"SELECT supply_id, kind AS "kind: MovementKind", quantity, unit_price, moved_on,
                  plot_id, note, paid_from AS "paid_from: PaidFrom", payer
           FROM stock_movements WHERE id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Phiếu xuất do nhật ký canh tác tự tạo.
pub async fn insert_farm_log_issue(
    db: impl PgExecutor<'_>,
    farm_log_id: Uuid,
    created_by: Uuid,
    movement: &MovementRecord,
) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO stock_movements
             (farm_log_id, supply_id, kind, quantity, moved_on, plot_id, note, created_by)
         VALUES ($1, $2, 'issue', $3, $4, $5, $6, $7)
         RETURNING id",
        farm_log_id,
        movement.supply_id,
        movement.quantity,
        movement.moved_on,
        movement.plot_id,
        movement.note,
        created_by
    )
    .fetch_one(db)
    .await
}

pub async fn is_from_farm_log(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT farm_log_id IS NOT NULL AS "is_from_farm_log!"
           FROM stock_movements WHERE id = $1"#,
        id
    )
    .fetch_one(db)
    .await
}

/// Xếp theo vật tư để hai người hủy cùng lúc khóa theo cùng thứ tự.
pub async fn list_farm_log_issues(
    db: impl PgExecutor<'_>,
    farm_log_id: Uuid,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        "SELECT id FROM stock_movements WHERE farm_log_id = $1 ORDER BY supply_id",
        farm_log_id
    )
    .fetch_all(db)
    .await
}

/// Dòng đảo ghi vào ngày bấm hủy.
pub async fn insert_reversal(
    db: impl PgExecutor<'_>,
    id: Uuid,
    movement: &MovementRecord,
    today: NaiveDate,
    created_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO stock_movements
             (supply_id, kind, quantity, moved_on, plot_id, reverses_id, created_by)
         VALUES ($1, 'reversal', $2, $3, $4, $5, $6)",
        movement.supply_id,
        movement.quantity,
        today,
        movement.plot_id,
        id,
        created_by
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn list_movements(
    db: impl PgExecutor<'_>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<Movement>> {
    sqlx::query_as!(
        Movement,
        r#"SELECT m.id, m.kind AS "kind: MovementKind", s.name AS supply_name, s.unit, m.quantity,
                  m.unit_price, m.moved_on, p.name AS "plot_name?", h.name AS "hill_name?",
                  m.note, u.full_name AS created_by_name,
                  EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)
                      AS "is_reversed!",
                  m.farm_log_id IS NOT NULL AS "is_from_farm_log!"
           FROM stock_movements m
           JOIN supplies s ON s.id = m.supply_id
           JOIN users u ON u.id = m.created_by
           LEFT JOIN plots p ON p.id = m.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE m.kind <> 'reversal'
           ORDER BY m.moved_on DESC, m.id DESC
           LIMIT $1 OFFSET $2"#,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

/// Tiền mua = số lượng x giá của từng phiếu nhập, mỗi phiếu làm tròn tới 1 đồng. Bỏ phiếu đã hủy.
pub async fn bought_total(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<BoughtTotal> {
    sqlx::query_as!(
        BoughtTotal,
        r#"SELECT COALESCE(SUM(ROUND(m.quantity * m.unit_price)), 0) AS "amount!",
                  COUNT(*) AS "count!",
                  COUNT(*) FILTER (WHERE m.unit_price IS NULL) AS "unpriced_count!"
           FROM stock_movements m
           WHERE m.kind = 'receipt' AND m.moved_on BETWEEN $1 AND $2
             AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}

/// Phần mua chịu trong `bought_total`.
pub async fn bought_on_credit(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Decimal> {
    sqlx::query_scalar!(
        r#"SELECT COALESCE(SUM(ROUND(m.quantity * m.unit_price)), 0) AS "amount!"
           FROM stock_movements m
           WHERE m.kind = 'receipt' AND m.paid_from = 'credit' AND m.moved_on BETWEEN $1 AND $2
             AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}

/// Từng vật tư mua về trong kỳ, tính tiền như `bought_total`. Tốn nhiều tiền đứng trước.
pub async fn list_bought(
    db: impl PgExecutor<'_>,
    period: Period,
) -> sqlx::Result<Vec<BoughtSupply>> {
    sqlx::query_as!(
        BoughtSupply,
        r#"SELECT s.id AS supply_id, s.name, s.category AS "category: SupplyCategory", s.unit,
                  SUM(m.quantity) AS "quantity!",
                  COALESCE(SUM(ROUND(m.quantity * m.unit_price)), 0) AS "amount!",
                  COUNT(*) FILTER (WHERE m.unit_price IS NULL) AS "unpriced_count!"
           FROM stock_movements m
           JOIN supplies s ON s.id = m.supply_id
           WHERE m.kind = 'receipt' AND m.moved_on BETWEEN $1 AND $2
             AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)
           GROUP BY s.id
           ORDER BY 6 DESC, lower(s.name), s.id"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

/// Tiền hàng đã dùng theo nhập trước xuất trước: xếp mọi phiếu nhập nối đuôi nhau, mọi phiếu
/// xuất nối đuôi nhau, phần nào chồng lên nhau thì lấy giá của phiếu nhập đó. Bỏ phiếu đã hủy.
/// Mỗi vật tư của mỗi đồi làm tròn tới 1 đồng.
pub async fn list_used(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Vec<UsedRow>> {
    sqlx::query_as!(
        UsedRow,
        r#"WITH spans AS (
               SELECT m.supply_id, m.kind, m.unit_price, m.moved_on, m.plot_id,
                      SUM(m.quantity) OVER earlier - m.quantity AS start_at,
                      SUM(m.quantity) OVER earlier AS end_at
               FROM stock_movements m
               WHERE m.kind IN ('receipt', 'issue')
                 AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)
               WINDOW earlier AS (PARTITION BY m.supply_id, m.kind ORDER BY m.moved_on, m.id)
           ), parts AS (
               SELECT i.supply_id, i.plot_id, r.unit_price,
                      LEAST(i.end_at, r.end_at) - GREATEST(i.start_at, r.start_at) AS quantity
               FROM spans i
               JOIN spans r ON r.supply_id = i.supply_id AND r.kind = 'receipt'
                           AND r.start_at < i.end_at AND r.end_at > i.start_at
               WHERE i.kind = 'issue' AND i.moved_on BETWEEN $1 AND $2
           )
           SELECT h.name AS "hill_name?", s.id AS supply_id, s.name, s.unit,
                  SUM(p.quantity) AS "quantity!",
                  COALESCE(ROUND(SUM(p.quantity * p.unit_price)), 0) AS "amount!",
                  BOOL_OR(p.unit_price IS NULL) AS "has_unpriced!"
           FROM parts p
           JOIN supplies s ON s.id = p.supply_id
           LEFT JOIN plots l ON l.id = p.plot_id
           LEFT JOIN hills h ON h.id = l.hill_id
           GROUP BY h.id, h.name, s.id
           ORDER BY h.name NULLS LAST, 6 DESC, lower(s.name), s.id"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

/// Nhóm của từng loại thuốc còn trong Kho, mỗi loại một dòng. Không lấy tên, số lượng.
pub async fn list_groups_in_stock(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Vec<String>>> {
    sqlx::query_scalar!(
        "SELECT DISTINCT moa_groups
         FROM supplies
         WHERE is_active AND category = 'pesticide' AND quantity > 0 AND moa_groups <> '{}'
         ORDER BY moa_groups"
    )
    .fetch_all(db)
    .await
}
