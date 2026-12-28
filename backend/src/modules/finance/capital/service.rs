use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{CapitalEntry, CapitalFilter, CapitalInput, CapitalKind, CapitalSummary},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{
        audit::{self, AuditEntry},
        number::validate_positive,
        pagination::{Page, PageQuery},
        text::validate_text,
    },
};

const ENTITY: &str = "capital_entries";

pub async fn list(
    db: &PgPool,
    filter: &CapitalFilter,
    page: &PageQuery,
) -> Result<Page<CapitalEntry>, AppError> {
    let limit = page.limit();
    let rows = repo::list(db, filter.kind, limit + 1, page.offset()).await?;
    Ok(Page::from_rows(rows, limit))
}

/// Công thức Hy chốt ngày 28/12/2026: cộng từng loại từ trước tới nay.
/// Nợ gốc còn lại = vay - trả gốc. Còn gửi = gửi - rút. Còn ứng = tạm ứng - hoàn.
pub async fn summary(db: &PgPool) -> Result<CapitalSummary, AppError> {
    let totals = repo::totals(db).await?;
    let sum = |kind| {
        totals
            .iter()
            .find(|total| total.kind == kind)
            .map_or(Decimal::ZERO, |total| total.amount)
    };
    Ok(CapitalSummary {
        loan_left: sum(CapitalKind::Loan) - sum(CapitalKind::LoanRepayment),
        deposit_left: sum(CapitalKind::Deposit) - sum(CapitalKind::DepositWithdrawal),
        advance_left: sum(CapitalKind::Advance) - sum(CapitalKind::AdvanceReturn),
        totals,
    })
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: CapitalInput) -> Result<(), AppError> {
    // Bước 1: Validate
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    let input = CapitalInput {
        amount: validate_positive(input.amount, 0, "Số tiền")?,
        party: validate_text(&input.party, 100, "Tên người hoặc ngân hàng")?,
        note: note.into(),
        ..input
    };

    // Bước 2: Lưu. Trùng request_id thì đối chiếu với khoản đã ghi
    let mut tx = db.begin().await?;
    let Some(id) = repo::insert(&mut *tx, actor.id, &input).await? else {
        return if repo::is_saved(&mut *tx, actor.id, &input).await? {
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
