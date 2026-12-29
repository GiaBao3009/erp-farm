use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{CreditInput, Payable, PayableInput, PayableKind, PaymentInput},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::{
        capital::ledger::{
            self,
            model::{CapitalInput, CapitalKind},
        },
        finance::expenses::{self, model::ExpenseInput},
    },
    shared::{
        audit::{self, AuditEntry},
        number::validate_positive,
        text::validate_text,
    },
};

const ENTITY: &str = "payables";

pub async fn list(db: &PgPool) -> Result<Vec<Payable>, AppError> {
    Ok(repo::list(db).await?)
}

fn validate(input: PayableInput) -> Result<PayableInput, AppError> {
    let note = input.note.trim();
    if note.chars().count() > 300 {
        return Err(AppError::validation("Ghi chú tối đa 300 ký tự"));
    }
    if input
        .due_on
        .is_some_and(|due_on| due_on < input.incurred_on)
    {
        return Err(AppError::validation(
            "Ngày hẹn trả không được trước ngày nợ",
        ));
    }
    Ok(PayableInput {
        party: validate_text(&input.party, 100, "Trả cho ai")?,
        amount: validate_positive(input.amount, 0, "Số tiền")?,
        note: note.into(),
        ..input
    })
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: PayableInput) -> Result<(), AppError> {
    if input.kind == PayableKind::Supply {
        return Err(AppError::validation(
            "Vật tư mua chịu thì ghi ở Kho, lúc nhập kho",
        ));
    }
    let mut tx = db.begin().await?;
    create_in(&mut tx, actor, input, None).await?;
    tx.commit().await?;
    Ok(())
}

async fn create_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: PayableInput,
    movement_id: Option<Uuid>,
) -> Result<(), AppError> {
    let input = validate(input)?;
    let Some(id) = repo::insert(&mut *connection, actor.id, &input, movement_id).await? else {
        return if repo::is_saved(&mut *connection, actor.id, &input).await? {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "Khoản này đã được lưu ở lần bấm trước. Quay lại danh sách để xem".into(),
            ))
        };
    };
    record(connection, actor, "create", id, None, Some(&input)).await
}

/// Cho Kho: phiếu nhập mua chịu sinh ra một khoản còn phải trả, trong transaction của Kho.
pub async fn create_for_receipt(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    movement_id: Uuid,
    (supply_name, amount, moved_on): (&str, Decimal, NaiveDate),
    credit: CreditInput,
) -> Result<(), AppError> {
    let input = PayableInput {
        request_id: movement_id,
        kind: PayableKind::Supply,
        party: validate_text(&credit.seller, 100, "Tên người bán")?,
        amount,
        incurred_on: moved_on,
        due_on: credit.due_on,
        note: supply_name.into(),
    };
    create_in(connection, actor, input, Some(movement_id)).await
}

/// Cho Kho: hủy phiếu nhập mua chịu thì hết nợ. Đã trả một phần thì phải xóa lần trả trước.
pub async fn remove_for_receipt(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    movement_id: Uuid,
) -> Result<(), AppError> {
    match repo::find_by_movement(&mut *connection, movement_id).await? {
        Some(id) => remove_in(connection, actor, id).await,
        None => Ok(()),
    }
}

/// Trả một lần. Đất, tài sản vào Tài chính; việc khác vào Chi phí khác lúc trả.
/// Vật tư mua chịu đã nằm trong Chi phí từ lúc nhập kho nên lần trả chỉ làm quỹ giảm.
pub async fn pay(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PaymentInput,
) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let payable = repo::lock(&mut *tx, id).await?.ok_or(AppError::NotFound)?;
    let kind = match payable.kind {
        PayableKind::Land => Some(CapitalKind::LandPurchase),
        PayableKind::Asset => Some(CapitalKind::AssetPurchase),
        PayableKind::Supply => Some(CapitalKind::SupplierPayment),
        PayableKind::Other => None,
    };
    let note = match input.note.trim() {
        "" => payable.note,
        note => note.into(),
    };
    if let Some(kind) = kind {
        let entry = CapitalInput {
            request_id: input.request_id,
            kind,
            entered_on: input.paid_on,
            amount: input.amount,
            party: payable.party,
            note,
            paid_from: input.paid_from,
            payer: input.payer,
            due_on: None,
            annual_rate: None,
            loan_id: None,
        };
        ledger::service::create_in(&mut tx, actor, entry, Some(id)).await?;
    } else {
        let note = if note.is_empty() {
            format!("Trả {}", payable.party)
        } else {
            format!("{note} (trả {})", payable.party)
        };
        let expense = ExpenseInput {
            request_id: input.request_id,
            spent_on: input.paid_on,
            amount: input.amount,
            note,
            paid_from: input.paid_from,
            payer: input.payer,
        };
        expenses::service::create_in(&mut tx, actor, expense, Some(id)).await?;
    }
    check_not_overpaid(&mut tx, id).await?;
    tx.commit().await?;
    Ok(())
}

/// Gọi sau khi ghi hoặc sửa một lần trả, trong cùng transaction.
pub async fn check_not_overpaid(connection: &mut PgConnection, id: Uuid) -> Result<(), AppError> {
    let payable = repo::lock(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if repo::paid(connection, id).await? > payable.amount {
        return Err(AppError::validation("Số tiền trả nhiều hơn số còn nợ"));
    }
    Ok(())
}

pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PayableInput,
) -> Result<(), AppError> {
    let input = validate(input)?;
    let mut tx = db.begin().await?;
    let before = repo::lock(&mut *tx, id).await?.ok_or(AppError::NotFound)?;
    // Khoản mua chịu lấy số tiền và ngày từ phiếu nhập kho
    let is_supply = before.kind == PayableKind::Supply;
    if is_supply && (input.amount != before.amount || input.incurred_on != before.incurred_on) {
        return Err(AppError::validation(
            "Số tiền và ngày lấy từ phiếu nhập kho. Sai thì hủy phiếu ở Kho rồi nhập lại",
        ));
    }
    let has_payments = !repo::paid(&mut *tx, id).await?.is_zero();
    if input.kind != before.kind && (is_supply || has_payments || input.kind == PayableKind::Supply)
    {
        return Err(AppError::validation(
            "Khoản này đã có lần trả hoặc nối với Kho nên không đổi loại được",
        ));
    }
    repo::update(&mut *tx, id, &input).await?;
    check_not_overpaid(&mut tx, id).await?;
    record(&mut tx, actor, "update", id, Some(&before), Some(&input)).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::lock(&mut *tx, id).await?.ok_or(AppError::NotFound)?;
    if before.kind == PayableKind::Supply {
        return Err(AppError::Conflict(
            "Khoản này do phiếu nhập kho tạo. Hãy hủy phiếu ở Kho".into(),
        ));
    }
    remove_in(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(())
}

async fn remove_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<(), AppError> {
    let before = repo::lock(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if !repo::paid(&mut *connection, id).await?.is_zero() {
        return Err(AppError::Conflict(
            "Khoản này đã trả một phần. Xóa các lần trả trước".into(),
        ));
    }
    repo::delete(&mut *connection, id).await?;
    record(connection, actor, "delete", id, Some(&before), None).await
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    before: Option<&PayableInput>,
    after: Option<&PayableInput>,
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
