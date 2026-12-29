use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        BookFilter, BookLine, CapitalInput, CapitalKind, CapitalSummary, KindTotal, Loan, MonthFlow,
    },
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, CAPITAL_LEDGER, LABOR_SALARIES, LABOR_WORK_ORDERS, Screen},
    },
    error::AppError,
    modules::{capital::payables, finance::expenses, warehouse::stock},
    shared::{
        audit::{self, AuditEntry},
        money_source::{PaidFrom, validate_payer},
        number::validate_positive,
        pagination::{Page, PageQuery},
        period::Period,
        text::validate_text,
    },
};

const ENTITY: &str = "capital_entries";

/// Hy chốt ngày 29/12/2026: Sổ ghi gồm mọi tiền vào, tiền ra của vườn. Lương và tiền thợ chỉ hiện
/// tổng với người không được xem lương, xem tiền khoán.
pub async fn book(
    db: &PgPool,
    actor: &CurrentUser,
    period: Period,
    filter: &BookFilter,
    page: &PageQuery,
) -> Result<Page<BookLine>, AppError> {
    let can_view = |screen: Screen| actor.permissions.allows(screen.code, Action::View);
    let access = repo::BookAccess {
        labor: can_view(LABOR_WORK_ORDERS),
        salaries: can_view(LABOR_SALARIES),
    };
    let period = period.validate()?;
    let limit = page.limit();
    let rows = repo::list_book(db, period, filter, access, limit + 1, page.offset()).await?;
    Ok(Page::from_rows(rows, limit))
}

/// Trang Nợ mở được bằng quyền Còn phải trả, nhưng nợ vay và quỹ thì phải có quyền Tài chính.
pub fn check_can_view(actor: &CurrentUser) -> Result<(), AppError> {
    if actor.permissions.allows(CAPITAL_LEDGER.code, Action::View) {
        Ok(())
    } else {
        Err(AppError::Forbidden("Bạn không được xem Tài chính"))
    }
}

/// Từ ngày đầu tiên app nhận tới hết `to`.
fn until(to: NaiveDate) -> Period {
    Period {
        from: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap_or(to),
        to,
    }
}

fn sum_of(totals: &[KindTotal], kind: CapitalKind) -> Decimal {
    totals
        .iter()
        .find(|total| total.kind == kind)
        .map_or(Decimal::ZERO, |total| total.amount)
}

fn sum_income(totals: &[KindTotal], is_income: bool) -> Decimal {
    totals
        .iter()
        .filter(|total| total.kind.is_income() == is_income && !total.kind.is_transfer())
        .map(|total| total.amount)
        .sum()
}

/// Hy chốt ngày 29/12/2026: người góp trả hộ thì chỉ ghi một lần ở khoản chi. Số đó cộng vào loại
/// Ứng tiền túi, nên khoản chi bằng tiền túi không làm quỹ giảm.
async fn totals_in(db: &PgPool, period: Period) -> Result<Vec<KindTotal>, AppError> {
    let mut totals = repo::totals(db, period).await?;
    let by_members = repo::accounts(db, period).await?.by_members;
    if by_members.is_zero() {
        return Ok(totals);
    }
    let kind = CapitalKind::MemberAdvance;
    match totals.iter_mut().find(|total| total.kind == kind) {
        Some(total) => total.amount += by_members,
        None => totals.push(KindTotal {
            kind,
            amount: by_members,
        }),
    }
    Ok(totals)
}

/// Chi phí vườn đã thật sự trả tiền: bớt vật tư mua chịu, phần đó tính khi trả người bán.
async fn paid_farm_cost(db: &PgPool, period: Period) -> Result<Decimal, AppError> {
    let on_credit = stock::service::bought_on_credit(db, period).await?;
    Ok(expenses::service::farm_total(db, period).await? - on_credit)
}

/// Công thức Hy chốt ngày 28/12/2026: cộng từng loại từ trước tới nay.
/// Nợ gốc còn lại = vay - trả gốc. Còn gửi = gửi - rút. Còn ứng = tạm ứng - hoàn.
/// Hy chốt ngày 29/12/2026: tiền còn trong quỹ = mọi khoản tiền vào - mọi khoản tiền ra
/// - mọi khoản ở menu Chi phí.
pub async fn summary(db: &PgPool) -> Result<CapitalSummary, AppError> {
    summary_until(db, repo::today(db).await?).await
}

/// Như trên, tính tới hết ngày `to`. Dùng cho file Excel của một tháng cũ.
pub async fn summary_until(db: &PgPool, to: NaiveDate) -> Result<CapitalSummary, AppError> {
    let period = until(to);
    let totals = totals_in(db, period).await?;
    let farm_cost = paid_farm_cost(db, period).await?;
    let accounts = repo::accounts(db, period).await?;
    let left = |plus, minus| sum_of(&totals, plus) - sum_of(&totals, minus);
    Ok(CapitalSummary {
        fund_left: sum_income(&totals, true) - sum_income(&totals, false) - farm_cost,
        cash_left: accounts.cash,
        bank_left: accounts.bank,
        farm_cost,
        loan_left: left(CapitalKind::Loan, CapitalKind::LoanRepayment),
        deposit_left: left(CapitalKind::Deposit, CapitalKind::DepositWithdrawal),
        advance_left: left(CapitalKind::Advance, CapitalKind::AdvanceReturn),
        member_advance_left: left(CapitalKind::MemberAdvance, CapitalKind::MemberAdvanceReturn),
        member_debts: repo::list_member_debts(db, period).await?,
        members: repo::list_members(db, period).await?,
        lenders: repo::list_lenders(db, period).await?,
        totals,
    })
}

/// Tiền đầu tháng, vào, ra, cuối tháng. Cuối tháng = đầu tháng + vào - ra.
pub async fn month(db: &PgPool, period: Period) -> Result<MonthFlow, AppError> {
    let period = period.validate()?;
    let before = period
        .from
        .pred_opt()
        .ok_or_else(|| AppError::validation("Ngày không hợp lệ"))?;
    let opening = summary_until(db, before).await?.fund_left;
    let totals = totals_in(db, period).await?;
    let farm_cost = paid_farm_cost(db, period).await?;
    let income = sum_income(&totals, true);
    let spending = sum_income(&totals, false) + farm_cost;
    Ok(MonthFlow {
        opening,
        income,
        spending,
        closing: opening + income - spending,
        totals,
        farm_cost,
    })
}

pub async fn loans(db: &PgPool) -> Result<Vec<Loan>, AppError> {
    Ok(repo::list_loans(db).await?)
}

/// Cho form sửa.
pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<CapitalInput, AppError> {
    let (input, _) = repo::lock(db, id).await?.ok_or(AppError::NotFound)?;
    Ok(input)
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: CapitalInput) -> Result<(), AppError> {
    if input.kind == CapitalKind::SupplierPayment {
        return Err(AppError::validation(
            "Trả tiền mua chịu thì ghi ở Còn phải trả",
        ));
    }
    let mut tx = db.begin().await?;
    create_in(&mut tx, actor, input, None).await?;
    tx.commit().await?;
    Ok(())
}

/// Cũng dùng khi xem trước file Excel, để báo lỗi từng dòng.
pub(super) fn validate(input: CapitalInput) -> Result<CapitalInput, AppError> {
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    let can_be_paid_by_member = matches!(
        input.kind,
        CapitalKind::LandPurchase
            | CapitalKind::AssetPurchase
            | CapitalKind::LoanInterest
            | CapitalKind::LoanRepayment
            | CapitalKind::SupplierPayment
    );
    if input.paid_from == PaidFrom::Member && !can_be_paid_by_member {
        return Err(AppError::validation("Loại này không ghi trả hộ được"));
    }
    if input.kind != CapitalKind::Loan && (input.due_on.is_some() || input.annual_rate.is_some()) {
        return Err(AppError::validation(
            "Chỉ khoản vay mới có ngày đáo hạn và lãi suất",
        ));
    }
    if input.kind != CapitalKind::LoanRepayment && input.loan_id.is_some() {
        return Err(AppError::validation("Chỉ trả nợ gốc mới chọn khoản vay"));
    }
    if input.due_on.is_some_and(|due_on| due_on < input.entered_on) {
        return Err(AppError::validation(
            "Ngày đáo hạn không được trước ngày vay",
        ));
    }
    let annual_rate = input
        .annual_rate
        .map(|rate| validate_positive(rate, 2, "Lãi suất"))
        .transpose()?;
    if annual_rate.is_some_and(|rate| rate > Decimal::ONE_HUNDRED) {
        return Err(AppError::validation("Lãi suất tối đa 100% một năm"));
    }
    // Chuyển giữa tiền mặt và ngân hàng thì không có tên người
    let party = if input.kind.is_transfer() {
        input.kind.label().into()
    } else {
        validate_text(&input.party, 100, "Tên người hoặc ngân hàng")?
    };
    Ok(CapitalInput {
        amount: validate_positive(input.amount, 0, "Số tiền")?,
        party,
        note: note.into(),
        payer: validate_payer(input.paid_from, &input.payer)?,
        annual_rate,
        ..input
    })
}

/// Khoản vay còn đó và không trả gốc quá số đã vay. Gọi sau khi ghi, trong cùng transaction.
async fn check_loan(connection: &mut PgConnection, loan_id: Uuid) -> Result<(), AppError> {
    let missing = || AppError::validation("Khoản vay đã chọn không còn");
    let (loan, _) = repo::lock(&mut *connection, loan_id)
        .await?
        .filter(|(loan, _)| loan.kind == CapitalKind::Loan)
        .ok_or_else(missing)?;
    let repaid = repo::repaid(&mut *connection, loan_id).await?;
    if repaid > loan.amount {
        return Err(AppError::validation(
            "Tiền trả gốc nhiều hơn số còn nợ của khoản vay này",
        ));
    }
    Ok(())
}

/// Chạy trong transaction có sẵn khi trả một khoản còn nợ.
pub async fn create_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: CapitalInput,
    payable_id: Option<Uuid>,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let input = validate(input)?;

    // Bước 2: Lưu. Trùng request_id thì đối chiếu với khoản đã ghi
    let inserted = repo::insert(&mut *connection, actor.id, &input, payable_id)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(error, AppError::validation("Khoản vay đã chọn không còn"))
        })?;
    let Some(id) = inserted else {
        return if repo::is_saved(&mut *connection, actor.id, &input).await? {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "Khoản này đã được lưu ở lần bấm trước. Quay lại danh sách để xem".into(),
            ))
        };
    };
    if let Some(loan_id) = input.loan_id {
        check_loan(connection, loan_id).await?;
    }

    // Bước 3: Ghi nhật ký chỉnh sửa
    record(connection, actor, "create", id, None, Some(&input)).await
}

/// Hy chốt ngày 29/12/2026: khoản đã ghi thì sửa được. Số cũ và số mới nằm trong `audit_logs`.
pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: CapitalInput,
) -> Result<(), AppError> {
    // Bước 1: Khóa dòng, khoản đang nối với khoản khác thì giữ nguyên loại
    let input = validate(input)?;
    let mut tx = db.begin().await?;
    let (before, payable_id) = repo::lock(&mut *tx, id).await?.ok_or(AppError::NotFound)?;
    let has_repayments = repo::has_repayments(&mut *tx, id).await?;
    if input.kind != before.kind
        && (payable_id.is_some() || has_repayments || input.kind == CapitalKind::SupplierPayment)
    {
        return Err(AppError::validation(
            "Khoản này đang nối với khoản khác nên không đổi loại được",
        ));
    }

    // Bước 2: Lưu, rồi kiểm tra không trả quá số còn nợ
    repo::update(&mut *tx, id, &input).await.map_err(|error| {
        AppError::on_foreign_key(error, AppError::validation("Khoản vay đã chọn không còn"))
    })?;
    if has_repayments {
        check_loan(&mut tx, id).await?;
    }
    if let Some(loan_id) = input.loan_id {
        check_loan(&mut tx, loan_id).await?;
    }
    if let Some(payable_id) = payable_id {
        payables::service::check_not_overpaid(&mut tx, payable_id).await?;
    }
    record(&mut tx, actor, "update", id, Some(&before), Some(&input)).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::delete(&mut *tx, id)
        .await
        .map_err(|error| {
            let message = "Khoản vay này đã có lần trả gốc. Xóa các lần trả gốc trước";
            AppError::on_foreign_key(error, AppError::Conflict(message.into()))
        })?
        .ok_or(AppError::NotFound)?;
    record(&mut tx, actor, "delete", id, Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    before: Option<&CapitalInput>,
    after: Option<&CapitalInput>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: ENTITY,
        entity_id: id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}
