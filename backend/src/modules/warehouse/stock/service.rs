use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        BoughtTotal, HillUse, IssueInput, MoaIngredient, Movement, MovementKind, MovementRecord,
        PESTS, PlotOption, ReceiptInput, StockOverview, StockValue, Supply, SupplyCategory,
        SupplyInput, SupplyReport, SupplyStock, SupplyUse, SupplyValue, UsedSupply,
    },
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, WAREHOUSE_PRICES},
    },
    error::AppError,
    modules::capital::payables,
    shared::{
        audit::{self, AuditEntry},
        money_source::{PaidFrom, validate_payer},
        number::validate_positive,
        pagination::{Page, PageQuery},
        period::Period,
        photo::{MAX_THUMBNAIL_BYTES, read_jpeg},
        text::validate_text,
    },
};

const QUANTITY_SCALE: u32 = 3;
const DUPLICATE_SUPPLY: &str = "Đã có vật tư tên này";
const NOT_ENOUGH_TO_REVERSE: &str =
    "Hàng của phiếu nhập này đã xuất bớt nên không hủy được. Hủy phiếu xuất trước";

/// Nhóm thuốc còn trong Kho, để Sâu bệnh nhắc nhóm nào có sẵn.
pub async fn groups_in_stock(db: &PgPool) -> Result<Vec<Vec<String>>, AppError> {
    Ok(repo::list_groups_in_stock(db).await?)
}

pub async fn overview(db: &PgPool, actor: &CurrentUser) -> Result<StockOverview, AppError> {
    let counts = repo::count_on(db, repo::today(db).await?).await?;
    let supplies = repo::list_supplies(db).await?;
    let can_see_prices = can_see_prices(actor);
    let mut values: HashMap<Uuid, SupplyValue> = if can_see_prices {
        let values = repo::list_values(db).await?.into_iter();
        values.map(|value| (value.supply_id, value)).collect()
    } else {
        HashMap::new()
    };
    let supplies: Vec<SupplyStock> = supplies
        .into_iter()
        .map(|supply| {
            let value = values.remove(&supply.id);
            supply_stock(supply, value)
        })
        .collect();
    Ok(StockOverview {
        receipts_today: counts.receipts,
        issues_today: counts.issues,
        value: can_see_prices.then(|| stock_value(&supplies)),
        supplies,
    })
}

fn can_see_prices(actor: &CurrentUser) -> bool {
    actor
        .permissions
        .allows(WAREHOUSE_PRICES.code, Action::View)
}

/// Chỉ báo sắp hết khi đã đặt mức tối thiểu và số còn lại xuống dưới mức đó.
fn supply_stock(supply: Supply, value: Option<SupplyValue>) -> SupplyStock {
    SupplyStock {
        is_low: supply.is_active && supply.min_quantity.is_some_and(|min| supply.quantity < min),
        has_unpriced: value.as_ref().is_some_and(|value| value.has_unpriced),
        value: value.and_then(|value| value.value),
        supply,
    }
}

fn stock_value(supplies: &[SupplyStock]) -> StockValue {
    StockValue {
        total: supplies.iter().filter_map(|stock| stock.value).sum(),
        unpriced_count: supplies.iter().filter(|stock| stock.has_unpriced).count(),
    }
}

/// Vật tư xuống dưới mức tối thiểu, cho màn hình Tổng quan. Không có tiền.
pub async fn list_low(db: &PgPool) -> Result<Vec<Supply>, AppError> {
    let supplies = repo::list_supplies(db).await?;
    Ok(supplies
        .into_iter()
        .map(|supply| supply_stock(supply, None))
        .filter(|stock| stock.is_low)
        .map(|stock| stock.supply)
        .collect())
}

pub async fn create_supply(
    db: &PgPool,
    actor: &CurrentUser,
    input: SupplyInput,
) -> Result<Supply, AppError> {
    // Bước 1: Validate
    let input = validate_supply(input)?;
    let photo = read_photo(input.photo.as_deref())?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let mut supply = repo::insert_supply(&mut *tx, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_SUPPLY))?;
    if let Some(photo) = photo {
        supply.photo_at = repo::set_photo(&mut *tx, supply.id, photo.as_deref()).await?;
    }
    record(&mut tx, actor, "create", supply.id, None, Some(&supply)).await?;
    tx.commit().await?;
    Ok(supply)
}

/// Vật tư mới trên hóa đơn. Đã có tên này trong kho thì dùng luôn, nhưng đơn vị phải giống nhau.
pub async fn find_or_create_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: SupplyInput,
) -> Result<Uuid, AppError> {
    let input = validate_supply(input)?;
    if let Some(found) = repo::find_by_name(&mut *connection, &input.name).await? {
        if found.unit.to_lowercase() != input.unit.to_lowercase() {
            return Err(AppError::validation(format!(
                "{} trong Kho tính theo {}, hóa đơn ghi {}. Chọn vật tư đó và sửa lại số lượng",
                input.name, found.unit, input.unit
            )));
        }
        return Ok(found.id);
    }
    let supply = repo::insert_supply(&mut *connection, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_SUPPLY))?;
    record(connection, actor, "create", supply.id, None, Some(&supply)).await?;
    Ok(supply.id)
}

pub async fn update_supply(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: SupplyInput,
) -> Result<Supply, AppError> {
    // Bước 1: Validate
    let input = validate_supply(input)?;
    let photo = read_photo(input.photo.as_deref())?;

    // Bước 2: Đã nhập kho thì không đổi đơn vị, vì số cũ sẽ bị hiểu sai
    let mut tx = db.begin().await?;
    let before = repo::lock_supply(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if before.unit != input.unit && repo::has_movements(&mut *tx, id).await? {
        return Err(AppError::validation(
            "Vật tư đã nhập kho nên không đổi đơn vị được. Hãy thêm vật tư mới",
        ));
    }

    // Bước 3: Lưu và ghi nhật ký
    let mut after = repo::update_supply(&mut *tx, id, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_SUPPLY))?;
    if let Some(photo) = photo {
        after.photo_at = repo::set_photo(&mut *tx, id, photo.as_deref()).await?;
    }
    record(&mut tx, actor, "update", id, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}

/// Vật tư đã nhập kho thì không xóa được, chỉ ẩn. Khóa ngoại ở DB là nơi chặn.
pub async fn remove_supply(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::lock_supply(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::delete_supply(&mut *tx, id).await.map_err(|error| {
        AppError::on_foreign_key(
            error,
            AppError::Conflict(
                "Vật tư đã nhập kho nên không xóa được. Bỏ tick \"Đang dùng\" để ẩn".into(),
            ),
        )
    })?;
    record(&mut tx, actor, "delete", id, Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn photo(db: &PgPool, id: Uuid) -> Result<Vec<u8>, AppError> {
    repo::find_photo(db, id).await?.ok_or(AppError::NotFound)
}

/// Bảng tra hoạt chất ra nhóm IRAC, FRAC.
pub async fn moa_ingredients(db: &PgPool) -> Result<Vec<MoaIngredient>, AppError> {
    Ok(repo::list_moa_ingredients(db).await?)
}

pub async fn list_plots(db: &PgPool) -> Result<Vec<PlotOption>, AppError> {
    Ok(repo::list_plots(db).await?)
}

pub async fn receive(
    db: &PgPool,
    actor: &CurrentUser,
    input: ReceiptInput,
) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    receive_in(&mut tx, actor, input).await?;
    tx.commit().await?;
    Ok(())
}

/// Như trên, chạy trong transaction có sẵn khi lưu cả hóa đơn.
pub async fn receive_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: ReceiptInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    if input.unit_price.is_some() && !can_see_prices(actor) {
        return Err(AppError::Forbidden("Bạn không có quyền ghi giá mua"));
    }
    let is_credit = input.paid_from == PaidFrom::Credit;
    if input.unit_price.is_none() && input.paid_from != PaidFrom::Bank {
        return Err(AppError::validation(
            "Nhập giá mua thì mới ghi trả bằng gì hoặc mua chịu được",
        ));
    }
    let movement = MovementRecord {
        supply_id: input.supply_id,
        kind: MovementKind::Receipt,
        quantity: validate_positive(input.quantity, QUANTITY_SCALE, "Số lượng")?,
        unit_price: input
            .unit_price
            .map(|price| validate_positive(price, 0, "Giá mua"))
            .transpose()?,
        moved_on: input.moved_on,
        plot_id: None,
        note: validate_note(&input.note)?,
        payer: if is_credit {
            String::new()
        } else {
            validate_payer(input.paid_from, &input.payer)?
        },
        paid_from: input.paid_from,
    };
    validate_moved_on(connection, input.moved_on).await?;

    // Bước 2: Ghi sổ, rồi cộng vào số còn lại
    let supply = lock_supply(connection, movement.supply_id).await?;
    if let Some(id) = insert_once(connection, actor, input.request_id, &movement).await? {
        repo::change_quantity(&mut *connection, movement.supply_id, movement.quantity).await?;
        if is_credit {
            let credit = input
                .credit
                .ok_or_else(|| AppError::validation("Nhập tên người bán khi mua chịu"))?;
            // Làm tròn như `bought_total`
            let amount = (movement.quantity * movement.unit_price.unwrap_or_default())
                .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
            let bought = (supply.name.as_str(), amount, movement.moved_on);
            payables::service::create_for_receipt(connection, actor, id, bought, credit).await?;
        }
    }
    Ok(())
}

pub async fn issue(db: &PgPool, actor: &CurrentUser, input: IssueInput) -> Result<(), AppError> {
    // Bước 1: Validate
    let movement = MovementRecord {
        supply_id: input.supply_id,
        kind: MovementKind::Issue,
        quantity: validate_positive(input.quantity, QUANTITY_SCALE, "Số lượng")?,
        unit_price: None,
        moved_on: input.moved_on,
        plot_id: input.plot_id,
        note: validate_note(&input.note)?,
        paid_from: PaidFrom::Bank,
        payer: String::new(),
    };
    let mut tx = db.begin().await?;
    validate_moved_on(&mut tx, input.moved_on).await?;

    // Bước 2: Khóa số còn lại, ghi sổ, đủ hàng thì trừ
    let supply = lock_supply(&mut tx, movement.supply_id).await?;
    let inserted = insert_once(&mut tx, actor, input.request_id, &movement).await?;
    if inserted.is_some() {
        take(&mut tx, &supply, movement.quantity).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Xuất kho cho một dòng nhật ký canh tác, trong transaction của nhật ký.
/// `uses` đã được kiểm tra và xếp theo vật tư, để hai người ghi cùng lúc khóa theo cùng thứ tự.
pub async fn issue_for_farm_log(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    farm_log_id: Uuid,
    (plot_id, done_on): (Option<Uuid>, NaiveDate),
    uses: &[SupplyUse],
) -> Result<(), AppError> {
    for supply_use in uses {
        let movement = MovementRecord {
            supply_id: supply_use.supply_id,
            kind: MovementKind::Issue,
            quantity: supply_use.quantity,
            unit_price: None,
            moved_on: done_on,
            plot_id,
            note: String::new(),
            paid_from: PaidFrom::Bank,
            payer: String::new(),
        };
        let supply = lock_supply(connection, movement.supply_id).await?;
        let id =
            repo::insert_farm_log_issue(&mut *connection, farm_log_id, actor.id, &movement).await?;
        record_movement(connection, actor, "create", id, &movement).await?;
        take(connection, &supply, movement.quantity).await?;
    }
    Ok(())
}

/// Trả hàng lại kho khi hủy một dòng nhật ký canh tác.
pub async fn reverse_for_farm_log(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    farm_log_id: Uuid,
) -> Result<(), AppError> {
    for id in repo::list_farm_log_issues(&mut *connection, farm_log_id).await? {
        reverse_movement(connection, actor, id).await?;
    }
    Ok(())
}

/// Bớt số còn lại. Vật tư phải được khóa trước.
async fn take(
    connection: &mut PgConnection,
    supply: &Supply,
    quantity: Decimal,
) -> Result<(), AppError> {
    if supply.quantity < quantity {
        return Err(AppError::validation(format!(
            "{}: trong kho chỉ còn {} {}",
            supply.name,
            supply.quantity.normalize().to_string().replace('.', ","),
            supply.unit
        )));
    }
    repo::change_quantity(connection, supply.id, -quantity).await?;
    Ok(())
}

/// Vật tư đang dùng, để chọn khi ghi nhật ký canh tác. Không có tiền.
pub async fn list_active(db: &PgPool) -> Result<Vec<Supply>, AppError> {
    let mut supplies = repo::list_supplies(db).await?;
    supplies.retain(|supply| supply.is_active);
    Ok(supplies)
}

pub async fn list_movements(
    db: &PgPool,
    actor: &CurrentUser,
    page: &PageQuery,
) -> Result<Page<Movement>, AppError> {
    let limit = page.limit();
    let mut rows = repo::list_movements(db, limit + 1, page.offset()).await?;
    if !can_see_prices(actor) {
        for row in &mut rows {
            row.unit_price = None;
        }
    }
    Ok(Page::from_rows(rows, limit))
}

/// Hủy phiếu ghi sai: giữ dòng cũ, thêm dòng đảo và trả lại số trong kho.
pub async fn reverse(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    if repo::find_movement(&mut *tx, id).await?.is_none() {
        return Err(AppError::NotFound);
    }
    if repo::is_from_farm_log(&mut *tx, id).await? {
        return Err(AppError::Conflict(
            "Phiếu này do nhật ký canh tác tạo. Hãy hủy ở Nhật ký canh tác".into(),
        ));
    }
    reverse_movement(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(())
}

async fn reverse_movement(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<(), AppError> {
    // Bước 1: Lấy phiếu và khóa số còn lại
    let movement = repo::find_movement(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let supply = lock_supply(connection, movement.supply_id).await?;

    // Bước 2: Ghi dòng đảo, mỗi phiếu chỉ hủy được một lần. Mua chịu thì hết nợ theo
    payables::service::remove_for_receipt(connection, actor, id).await?;
    let today = repo::today(&mut *connection).await?;
    repo::insert_reversal(&mut *connection, id, &movement, today, actor.id)
        .await
        .map_err(|error| AppError::on_unique(error, "Phiếu này đã hủy rồi"))?;

    // Bước 3: Trả lại số trong kho
    let change = match movement.kind {
        MovementKind::Receipt if supply.quantity < movement.quantity => {
            return Err(AppError::Conflict(NOT_ENOUGH_TO_REVERSE.into()));
        }
        MovementKind::Receipt => -movement.quantity,
        MovementKind::Issue => movement.quantity,
        MovementKind::Reversal => return Err(AppError::NotFound),
    };
    repo::change_quantity(&mut *connection, movement.supply_id, change).await?;
    record_movement(connection, actor, "cancel", id, &movement).await
}

/// Khóa vật tư để hai người xuất cùng lúc không làm âm kho.
async fn lock_supply(connection: &mut PgConnection, id: Uuid) -> Result<Supply, AppError> {
    repo::lock_supply(connection, id)
        .await?
        .ok_or_else(|| AppError::validation("Vật tư không còn tồn tại"))
}

/// `None` là phiếu này đã ghi ở lần gửi trước (mất sóng, bấm hai lần), không trừ kho lần nữa.
async fn insert_once(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    request_id: Uuid,
    movement: &MovementRecord,
) -> Result<Option<Uuid>, AppError> {
    let inserted = repo::insert_movement(&mut *connection, request_id, actor.id, movement)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
        })?;
    if let Some(id) = inserted {
        record_movement(connection, actor, "create", id, movement).await?;
        return Ok(Some(id));
    }
    let saved = repo::find_by_request(connection, request_id, actor.id).await?;
    if saved.as_ref() == Some(movement) {
        Ok(None)
    } else {
        Err(AppError::Conflict(
            "Phiếu này đã được lưu ở lần bấm trước. Mở Sổ kho để xem lại".into(),
        ))
    }
}

async fn validate_moved_on(connection: &mut PgConnection, date: NaiveDate) -> Result<(), AppError> {
    if date > repo::today(connection).await? {
        return Err(AppError::validation("Ngày không được sau hôm nay"));
    }
    Ok(())
}

fn validate_supply(input: SupplyInput) -> Result<SupplyInput, AppError> {
    if let Some(days) = input.quarantine_days {
        if input.category != SupplyCategory::Pesticide {
            return Err(AppError::validation("Chỉ thuốc mới có số ngày cách ly"));
        }
        validate_quarantine_days(days)?;
    }
    let active_ingredients = input.active_ingredients.trim();
    let is_medicine =
        !active_ingredients.is_empty() || !input.pests.is_empty() || !input.moa_groups.is_empty();
    if is_medicine && input.category != SupplyCategory::Pesticide {
        return Err(AppError::validation(
            "Chỉ thuốc mới có hoạt chất và nhóm thuốc",
        ));
    }
    if active_ingredients.chars().count() > 300 {
        return Err(AppError::validation("Hoạt chất tối đa 300 ký tự"));
    }
    Ok(SupplyInput {
        active_ingredients: active_ingredients.into(),
        pests: validate_pests(input.pests)?,
        moa_groups: validate_moa_groups(input.moa_groups)?,
        name: validate_text(&input.name, 100, "Tên vật tư")?,
        unit: validate_text(&input.unit, 20, "Đơn vị")?,
        min_quantity: input
            .min_quantity
            .map(|value| validate_positive(value, QUANTITY_SCALE, "Mức tối thiểu"))
            .transpose()?,
        ..input
    })
}

/// Xếp lại và bỏ mã trùng.
fn validate_pests(mut pests: Vec<String>) -> Result<Vec<String>, AppError> {
    if pests.iter().any(|pest| !PESTS.contains(&pest.as_str())) {
        return Err(AppError::validation("Loại sâu bệnh không đúng"));
    }
    pests.sort();
    pests.dedup();
    Ok(pests)
}

/// Chỉ nhận dạng `IRAC 4A`, `FRAC M03`. Viết khác đi thì so trùng nhóm sẽ sai.
fn validate_moa_groups(groups: Vec<String>) -> Result<Vec<String>, AppError> {
    let invalid = || AppError::validation("Nhóm thuốc phải có dạng IRAC 4A hoặc FRAC 3");
    let mut groups = groups
        .into_iter()
        .map(|group| {
            let group = group.trim().to_uppercase();
            let (list, code) = group.split_once(' ').ok_or_else(invalid)?;
            let is_code = |code: &str| {
                (1..=5).contains(&code.len())
                    && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
            };
            if !matches!(list, "IRAC" | "FRAC") || !is_code(code) {
                return Err(invalid());
            }
            Ok(group)
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    groups.sort();
    groups.dedup();
    if groups.len() > 5 {
        return Err(AppError::validation("Mỗi loại thuốc tối đa 5 nhóm"));
    }
    Ok(groups)
}

/// `None` là giữ ảnh cũ, `Some(None)` là bỏ ảnh.
fn read_photo(photo: Option<&str>) -> Result<Option<Option<Vec<u8>>>, AppError> {
    match photo {
        None => Ok(None),
        Some("") => Ok(Some(None)),
        Some(text) => Ok(Some(Some(read_jpeg(text, MAX_THUMBNAIL_BYTES)?))),
    }
}

pub fn validate_quarantine_days(days: i32) -> Result<(), AppError> {
    if !(1..=365).contains(&days) {
        return Err(AppError::validation("Số ngày cách ly phải từ 1 đến 365"));
    }
    Ok(())
}

/// Cho trang Chi phí.
pub async fn bought_total(db: &PgPool, period: Period) -> Result<BoughtTotal, AppError> {
    Ok(repo::bought_total(db, period).await?)
}

/// Cho Tài chính: phần mua chịu, chưa trả tiền lúc nhập kho.
pub async fn bought_on_credit(db: &PgPool, period: Period) -> Result<Decimal, AppError> {
    Ok(repo::bought_on_credit(db, period).await?)
}

/// Cho thẻ Vật tư trong Chi phí. Hy chốt ngày 29/12/2026: xem cả đã mua và đã dùng theo đồi.
/// Tổng chi phí vẫn tính theo tiền mua, tiền đã dùng chỉ để xem.
pub async fn supply_report(db: &PgPool, period: Period) -> Result<SupplyReport, AppError> {
    let period = period.validate()?;
    let bought = repo::list_bought(db, period).await?;
    let mut hills: Vec<HillUse> = Vec::new();
    for row in repo::list_used(db, period).await? {
        // Các dòng của một đồi đứng liền nhau
        if hills
            .last()
            .is_none_or(|hill| hill.hill_name != row.hill_name)
        {
            hills.push(HillUse {
                hill_name: row.hill_name,
                amount: Decimal::ZERO,
                supplies: Vec::new(),
            });
        }
        if let Some(hill) = hills.last_mut() {
            hill.amount += row.amount;
            hill.supplies.push(UsedSupply {
                supply_id: row.supply_id,
                name: row.name,
                unit: row.unit,
                quantity: row.quantity,
                amount: row.amount,
                has_unpriced: row.has_unpriced,
            });
        }
    }
    Ok(SupplyReport {
        bought_amount: bought.iter().map(|supply| supply.amount).sum(),
        used_amount: hills.iter().map(|hill| hill.amount).sum(),
        bought,
        hills,
    })
}

fn validate_note(note: &str) -> Result<String, AppError> {
    let note = note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    Ok(note.into())
}

/// Phiếu kho không sửa, chỉ ghi mới hoặc hủy. Hủy thì `before` là phiếu bị hủy.
async fn record_movement(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    movement: &MovementRecord,
) -> Result<(), AppError> {
    let data = audit::snapshot(movement)?;
    let (before, after) = if action == "cancel" {
        (data, None)
    } else {
        (None, data)
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "stock_movements",
        entity_id: id,
        before,
        after,
    };
    audit::record(connection, entry).await?;
    Ok(())
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    entity_id: Uuid,
    before: Option<&Supply>,
    after: Option<&Supply>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "supplies",
        entity_id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}
