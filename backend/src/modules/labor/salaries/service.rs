use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{PayInput, PayMethod, Payment, Rate, Salary, SalaryReport},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::labor::{staff, work_orders::model::PaidTotal},
    shared::{
        audit::{self, AuditEntry},
        money_source::validate_payer,
        month::month_bounds,
        number::validate_positive,
        period::Period,
    },
};

const ENTITY: &str = "staff_salaries";

/// Cho trang Chi phí: lương đã trả, tính theo ngày trả.
pub async fn paid_total(db: &PgPool, period: Period) -> Result<PaidTotal, AppError> {
    Ok(repo::paid_total(db, period).await?)
}

/// Cho module staff: tháng có `date` của người này đã trả lương chưa.
pub async fn is_paid(
    connection: &mut PgConnection,
    staff_id: Uuid,
    date: NaiveDate,
) -> Result<bool, AppError> {
    let (month, _) = month_bounds(date)?;
    Ok(repo::is_paid(connection, staff_id, month).await?)
}

/// Công thức Hy chốt ngày 28/12/2026: lương tháng thì nghỉ không trừ, lương ngày thì
/// số ngày công x tiền một ngày, nửa ngày tính 0,5. Làm tròn tới 1 đồng.
fn salary_amount(rate: Rate, worked_days: Decimal) -> Decimal {
    match rate.pay_method {
        PayMethod::Monthly => rate.pay_rate,
        PayMethod::Daily => (rate.pay_rate * worked_days)
            .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero),
    }
}

pub async fn report(db: &PgPool, month: NaiveDate) -> Result<SalaryReport, AppError> {
    // Bước 1: Đọc ngày công, mức lương, các lần đã trả
    let (month, _) = month_bounds(month)?;
    let staff = staff::service::month_rows(db, month).await?;
    let rates = repo::list_rates(db).await?;
    let mut payments = repo::list_payments(db, month).await?;

    // Bước 2: Đã trả thì lấy đúng số lúc trả, chưa trả thì tính theo mức lương hiện tại.
    // Người đã nghỉ hẳn chỉ hiện ở tháng có đi làm hoặc đã trả lương
    let mut items = Vec::new();
    for person in staff {
        let payment = payments
            .iter()
            .position(|payment| payment.staff_id == person.id)
            .map(|index| payments.swap_remove(index));
        if !person.is_active && payment.is_none() && person.worked_days.is_zero() {
            continue;
        }
        let rate = payment.as_ref().map_or_else(
            || {
                let row = rates.iter().find(|rate| rate.staff_id == person.id)?;
                Some(Rate {
                    pay_method: row.pay_method,
                    pay_rate: row.pay_rate,
                })
            },
            |payment| {
                Some(Rate {
                    pay_method: payment.pay_method,
                    pay_rate: payment.pay_rate,
                })
            },
        );
        items.push(Salary {
            staff_id: person.id,
            name: person.name,
            position: person.position,
            worked_days: person.worked_days,
            pay_method: rate.map(|rate| rate.pay_method),
            pay_rate: rate.map(|rate| rate.pay_rate),
            amount: payment.as_ref().map_or_else(
                || rate.map(|rate| salary_amount(rate, person.worked_days)),
                |payment| Some(payment.amount),
            ),
            paid_on: payment.map(|payment| payment.paid_on),
        });
    }

    // Bước 3: Cộng tổng
    let paid = items
        .iter()
        .filter(|item| item.paid_on.is_some())
        .filter_map(|item| item.amount)
        .sum();
    let total: Decimal = items.iter().filter_map(|item| item.amount).sum();
    Ok(SalaryReport {
        total,
        paid,
        unpaid: total - paid,
        items,
    })
}

pub async fn set_rate(
    db: &PgPool,
    actor: &CurrentUser,
    staff_id: Uuid,
    input: Rate,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let rate = Rate {
        pay_rate: validate_positive(input.pay_rate, 0, "Mức lương")?,
        ..input
    };

    // Bước 2: Lưu và ghi nhật ký. Tháng đã trả giữ mức cũ
    let mut tx = db.begin().await?;
    staff::service::lock(&mut tx, staff_id).await?;
    let before = repo::find_rate(&mut *tx, staff_id).await?;
    repo::save_rate(&mut *tx, staff_id, rate).await?;
    record(
        &mut tx,
        actor,
        "set_rate",
        staff_id,
        before.as_ref(),
        Some(&rate),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn pay(
    db: &PgPool,
    actor: &CurrentUser,
    staff_id: Uuid,
    input: PayInput,
) -> Result<(), AppError> {
    // Bước 1: Validate ngày, người trả hộ
    let payer = validate_payer(input.paid_from, &input.payer)?;
    let (month, _) = month_bounds(input.month)?;
    let today = staff::service::today(db).await?;
    if month > today {
        return Err(AppError::validation("Chưa tới tháng này"));
    }
    if input.paid_on > today || input.paid_on < month {
        return Err(AppError::validation(
            "Ngày trả phải từ đầu tháng được trả tới hôm nay",
        ));
    }

    // Bước 2: Khóa người này rồi mới tính, để không ai sửa ngày công giữa chừng
    let mut tx = db.begin().await?;
    staff::service::lock(&mut tx, staff_id).await?;
    if repo::is_paid(&mut *tx, staff_id, month).await? {
        return Err(AppError::Conflict("Tháng này đã trả lương rồi".into()));
    }
    let rate = repo::find_rate(&mut *tx, staff_id)
        .await?
        .ok_or_else(|| AppError::validation("Chưa đặt mức lương cho người này"))?;
    let worked_days = staff::service::worked_days(&mut tx, staff_id, month).await?;
    let amount = salary_amount(rate, worked_days);
    if amount.is_zero() {
        return Err(AppError::validation(
            "Tháng này chưa có ngày công nào nên chưa có lương để trả",
        ));
    }
    if amount != input.amount {
        return Err(AppError::Conflict(
            "Ngày công hoặc mức lương vừa thay đổi. Tải lại trang rồi xem lại số tiền".into(),
        ));
    }

    // Bước 3: Lưu và ghi nhật ký
    let payment = Payment {
        staff_id,
        month,
        pay_method: rate.pay_method,
        pay_rate: rate.pay_rate,
        worked_days,
        amount,
        paid_on: input.paid_on,
        paid_from: input.paid_from,
        payer,
    };
    repo::insert_payment(&mut *tx, actor.id, &payment).await?;
    record(&mut tx, actor, "pay", staff_id, None, Some(&payment)).await?;
    tx.commit().await?;
    Ok(())
}

/// Bấm nhầm thì hủy lần trả, tháng đó chấm công lại được.
pub async fn cancel(
    db: &PgPool,
    actor: &CurrentUser,
    staff_id: Uuid,
    month: NaiveDate,
) -> Result<(), AppError> {
    let (month, _) = month_bounds(month)?;
    let mut tx = db.begin().await?;
    staff::service::lock(&mut tx, staff_id).await?;
    let before = repo::delete_payment(&mut *tx, staff_id, month)
        .await?
        .ok_or(AppError::NotFound)?;
    record(&mut tx, actor, "cancel_pay", staff_id, Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

async fn record<T: Serialize>(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    staff_id: Uuid,
    before: Option<&T>,
    after: Option<&T>,
) -> Result<(), AppError> {
    let snapshot = |data: Option<&T>| match data {
        Some(data) => audit::snapshot(data),
        None => Ok(None),
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: ENTITY,
        entity_id: staff_id,
        before: snapshot(before)?,
        after: snapshot(after)?,
    };
    audit::record(connection, entry).await?;
    Ok(())
}
