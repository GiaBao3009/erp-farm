use rust_decimal::{Decimal, RoundingStrategy::MidpointAwayFromZero};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Expense, ExpenseInput, ExpenseSummary},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, LABOR_SALARIES},
    },
    error::AppError,
    modules::{
        capital::payables,
        labor::{salaries, work_orders},
        warehouse::stock,
    },
    shared::{
        audit::{self, AuditEntry},
        money_source::validate_payer,
        number::validate_positive,
        pagination::{Page, PageQuery},
        period::Period,
        text::validate_text,
    },
};

const ENTITY: &str = "expenses";

pub async fn list(
    db: &PgPool,
    period: Period,
    page: &PageQuery,
) -> Result<Page<Expense>, AppError> {
    let limit = page.limit();
    let rows = repo::list(db, period.validate()?, limit + 1, page.offset()).await?;
    Ok(Page::from_rows(rows, limit))
}

/// Công thức Hy chốt ngày 28/12/2026: tổng = tiền khoán đã trả + lương đã trả (theo ngày trả)
/// + vật tư mua về kho (theo ngày nhập) + chi khác. Lãi vay không tính, xem ở Tài chính.
pub async fn summary(
    db: &PgPool,
    actor: &CurrentUser,
    period: Period,
) -> Result<ExpenseSummary, AppError> {
    let period = period.validate()?;
    let mut current = period_summary(db, actor, period).await?;
    if let Some(previous) = period.previous() {
        let previous = period_summary(db, actor, previous).await?.total;
        current.previous_total = Some(previous);
        current.change_percent = change_percent(current.total, previous);
    }
    Ok(current)
}

/// Công thức Hy chốt ngày 28/12/2026: (kỳ này - kỳ trước) / kỳ trước. Kỳ trước bằng 0 thì không tính.
fn change_percent(current: Decimal, previous: Decimal) -> Option<Decimal> {
    let ratio = (current - previous).checked_div(previous)?;
    Some((ratio * Decimal::ONE_HUNDRED).round_dp_with_strategy(0, MidpointAwayFromZero))
}

/// Cho Tài chính: mọi khoản chi của vườn, gồm cả lương. Chỉ trả số tổng, không tách lương ra.
pub async fn farm_total(db: &PgPool, period: Period) -> Result<Decimal, AppError> {
    let labor = work_orders::service::paid_total(db, period).await?.amount;
    let salaries = salaries::service::paid_total(db, period).await?.amount;
    let supplies = stock::service::bought_total(db, period).await?.amount;
    Ok(labor + salaries + supplies + repo::total(db, period).await?.amount)
}

/// Cho file Excel: mọi khoản chi khác trong kỳ, cũ đứng trước.
pub async fn list_all(db: &PgPool, period: Period) -> Result<Vec<Expense>, AppError> {
    let mut rows = repo::list(db, period, i64::MAX, 0).await?;
    rows.reverse();
    Ok(rows)
}

async fn period_summary(
    db: &PgPool,
    actor: &CurrentUser,
    period: Period,
) -> Result<ExpenseSummary, AppError> {
    let labor = work_orders::service::paid_total(db, period).await?;
    let can_view_salaries = actor.permissions.allows(LABOR_SALARIES.code, Action::View);
    let salaries = if can_view_salaries {
        Some(salaries::service::paid_total(db, period).await?)
    } else {
        None
    };
    let salary_amount = salaries.as_ref().map_or(Decimal::ZERO, |paid| paid.amount);
    let supplies = stock::service::bought_total(db, period).await?;
    let other = repo::total(db, period).await?;
    Ok(ExpenseSummary {
        total: labor.amount + salary_amount + supplies.amount + other.amount,
        labor,
        salaries,
        supplies,
        other_amount: other.amount,
        other_count: other.count,
        previous_total: None,
        change_percent: None,
    })
}

/// Cho form sửa.
pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<ExpenseInput, AppError> {
    let (input, _) = repo::lock(db, id).await?.ok_or(AppError::NotFound)?;
    Ok(input)
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: ExpenseInput) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    create_in(&mut tx, actor, input, None).await?;
    tx.commit().await?;
    Ok(())
}

/// Như trên, chạy trong transaction có sẵn khi lưu cả hóa đơn, hoặc khi trả một khoản còn nợ.
pub async fn create_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: ExpenseInput,
    payable_id: Option<Uuid>,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let input = validate(input)?;

    // Bước 2: Lưu. Trùng request_id thì đối chiếu với khoản đã ghi
    let Some(id) = repo::insert(&mut *connection, actor.id, &input, payable_id).await? else {
        return if repo::is_saved(&mut *connection, actor.id, &input).await? {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "Khoản này đã được lưu ở lần bấm trước. Quay lại danh sách để xem".into(),
            ))
        };
    };

    // Bước 3: Ghi nhật ký chỉnh sửa
    let entry = AuditEntry {
        user_id: actor.id,
        action: "create",
        entity: ENTITY,
        entity_id: id,
        before: None,
        after: audit::snapshot(&input)?,
    };
    audit::record(&mut *connection, entry).await?;
    Ok(())
}

/// Cũng dùng khi Tài chính xem trước file Excel, để báo lỗi từng dòng.
pub fn validate(input: ExpenseInput) -> Result<ExpenseInput, AppError> {
    Ok(ExpenseInput {
        amount: validate_positive(input.amount, 0, "Số tiền")?,
        note: validate_text(&input.note, 500, "Mua cái gì")?,
        payer: validate_payer(input.paid_from, &input.payer)?,
        ..input
    })
}

/// Hy chốt ngày 29/12/2026: khoản đã ghi thì sửa được. Số cũ và số mới nằm trong `audit_logs`.
pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: ExpenseInput,
) -> Result<(), AppError> {
    let input = validate(input)?;
    let mut tx = db.begin().await?;
    let (before, payable_id) = repo::lock(&mut *tx, id).await?.ok_or(AppError::NotFound)?;
    repo::update(&mut *tx, id, &input).await?;
    if let Some(payable_id) = payable_id {
        payables::service::check_not_overpaid(&mut tx, payable_id).await?;
    }
    let entry = AuditEntry {
        user_id: actor.id,
        action: "update",
        entity: ENTITY,
        entity_id: id,
        before: audit::snapshot(&before)?,
        after: audit::snapshot(&input)?,
    };
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::delete(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let entry = AuditEntry {
        user_id: actor.id,
        action: "delete",
        entity: ENTITY,
        entity_id: id,
        before: audit::snapshot(&before)?,
        after: None,
    };
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(())
}
