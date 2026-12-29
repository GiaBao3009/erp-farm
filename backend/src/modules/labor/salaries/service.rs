use chrono::NaiveDate;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        MonthPart, MonthSalary, PayInput, PayMethod, Payment, Rate, Salary, SalaryReport,
        SalaryWages,
    },
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, LABOR_SALARIES},
    },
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
/// Số lần trả lương gần đây hiện ở thẻ Tiền công
const RECENT_PAID: i64 = 24;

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
///
/// Hy chốt ngày 30/12/2026: lương tháng mà vào làm hoặc nghỉ hẳn giữa tháng thì chia theo số ngày,
/// lương tháng / số ngày trong tháng x số ngày từ lúc vào tới lúc nghỉ.
fn salary_amount(rate: Rate, worked_days: Decimal, part: Option<MonthPart>) -> Decimal {
    let amount = match (rate.pay_method, part) {
        (PayMethod::Monthly, None) => rate.pay_rate,
        (PayMethod::Monthly, Some(part)) => {
            rate.pay_rate * Decimal::from(part.days) / Decimal::from(part.month_days)
        }
        (PayMethod::Daily, _) => rate.pay_rate * worked_days,
    };
    amount.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)
}

/// Trống khi làm trọn tháng. Ngày vào và ngày nghỉ hẳn đều được tính.
fn month_part(
    month: NaiveDate,
    started_on: Option<NaiveDate>,
    ended_on: Option<NaiveDate>,
) -> Result<Option<MonthPart>, AppError> {
    let (start, next) = month_bounds(month)?;
    let started_on = started_on.filter(|day| *day > start);
    let ended_on = ended_on.filter(|day| day.succ_opt().is_some_and(|after| after < next));
    if started_on.is_none() && ended_on.is_none() {
        return Ok(None);
    }
    let from = started_on.unwrap_or(start).min(next);
    let until = ended_on.and_then(|day| day.succ_opt()).unwrap_or(next);
    Ok(Some(MonthPart {
        days: (until - from).num_days().max(0),
        month_days: (next - start).num_days(),
        started_on,
        ended_on,
    }))
}

/// Ghi mức lương luôn lúc thêm người thì cũng phải có quyền Sửa ở Lương.
pub fn can_set_rate(actor: &CurrentUser) -> bool {
    actor
        .permissions
        .allows(LABOR_SALARIES.code, Action::Update)
}

/// Cho thẻ Tiền công: lương còn phải trả của mọi tháng, người chưa có mức lương, các lần đã trả.
pub async fn wages(db: &PgPool) -> Result<SalaryWages, AppError> {
    Ok(SalaryWages {
        due: month_salaries(db, repo::list_unpaid_months(db).await?)
            .await?
            .into_iter()
            .filter(|item| item.salary.amount.is_some_and(|amount| !amount.is_zero()))
            .collect(),
        unrated: repo::list_unrated(db).await?,
        paid: month_salaries(db, repo::list_paid_months(db, RECENT_PAID).await?).await?,
    })
}

/// Giữ đúng thứ tự của `keys`. Mỗi tháng chỉ tính một lần.
async fn month_salaries(
    db: &PgPool,
    keys: Vec<(Uuid, NaiveDate)>,
) -> Result<Vec<MonthSalary>, AppError> {
    let mut reports: Vec<(NaiveDate, Vec<Salary>)> = Vec::new();
    let mut result = Vec::with_capacity(keys.len());
    for (staff_id, month) in keys {
        let index = match reports.iter().position(|(own, _)| *own == month) {
            Some(index) => index,
            None => {
                reports.push((month, report(db, month).await?.items));
                reports.len() - 1
            }
        };
        let items = &mut reports[index].1;
        if let Some(found) = items.iter().position(|item| item.staff_id == staff_id) {
            let salary = items.swap_remove(found);
            result.push(MonthSalary { month, salary });
        }
    }
    Ok(result)
}

pub async fn report(db: &PgPool, month: NaiveDate) -> Result<SalaryReport, AppError> {
    // Bước 1: Đọc ngày công, mức lương, các lần đã trả
    let (month, _) = month_bounds(month)?;
    let staff = staff::service::month_rows(db, month).await?;
    let rates = repo::list_rates(db).await?;
    let mut payments = repo::list_payments(db, month).await?;

    // Bước 2: Đã trả thì lấy đúng số lúc trả, chưa trả thì tính theo mức lương hiện tại.
    // Người đã nghỉ hẳn hoặc chưa vào làm chỉ hiện ở tháng có đi làm hoặc đã trả lương
    let mut items = Vec::new();
    for person in staff {
        let payment = payments
            .iter()
            .position(|payment| payment.staff_id == person.id)
            .map(|index| payments.swap_remove(index));
        let part = month_part(month, person.started_on, person.ended_on)?;
        let is_away = !person.is_active || part.is_some_and(|part| part.days == 0);
        if is_away && payment.is_none() && person.worked_days.is_zero() {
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
                || rate.map(|rate| salary_amount(rate, person.worked_days, part)),
                |payment| Some(payment.amount),
            ),
            part: part.filter(|_| {
                payment.is_none() && rate.is_some_and(|rate| rate.pay_method == PayMethod::Monthly)
            }),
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
    let mut tx = db.begin().await?;
    staff::service::lock(&mut tx, staff_id).await?;
    save_rate(&mut tx, actor, staff_id, input).await?;
    tx.commit().await?;
    Ok(())
}

/// Ghi mức lương trong transaction của người gọi. Tháng đã trả giữ mức cũ.
pub async fn save_rate(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    staff_id: Uuid,
    input: Rate,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let rate = Rate {
        pay_rate: validate_positive(input.pay_rate, 0, "Mức lương")?,
        ..input
    };

    // Bước 2: Lưu và ghi nhật ký
    let before = repo::find_rate(&mut *connection, staff_id).await?;
    repo::save_rate(&mut *connection, staff_id, rate).await?;
    let after = Some(&rate);
    record(
        connection,
        actor,
        "set_rate",
        staff_id,
        before.as_ref(),
        after,
    )
    .await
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
    let person = staff::service::month_row(&mut tx, staff_id, month).await?;
    let worked_days = person.worked_days;
    let part = month_part(month, person.started_on, person.ended_on)?;
    let amount = salary_amount(rate, worked_days, part);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    fn amount(started_on: Option<&str>, ended_on: Option<&str>) -> Decimal {
        let rate = Rate {
            pay_method: PayMethod::Monthly,
            pay_rate: Decimal::from(9_000_000),
        };
        let part = month_part(day("2026-12-01"), started_on.map(day), ended_on.map(day)).unwrap();
        salary_amount(rate, Decimal::ZERO, part)
    }

    #[test]
    fn monthly_pay_is_split_by_days_of_the_month() {
        let full = Decimal::from(9_000_000);
        // Làm trọn tháng, kể cả vào đúng ngày 1 và nghỉ đúng ngày cuối
        assert_eq!(amount(None, None), full);
        assert_eq!(amount(Some("2026-12-01"), Some("2026-12-31")), full);
        assert_eq!(amount(Some("2026-05-20"), Some("2027-02-03")), full);
        // Vào 16/12: 16 ngày. Nghỉ 15/12: 15 ngày. 10/12 tới 19/12: 10 ngày
        assert_eq!(amount(Some("2026-12-16"), None), Decimal::from(4_645_161));
        assert_eq!(amount(None, Some("2026-12-15")), Decimal::from(4_354_839));
        let ten_days = amount(Some("2026-12-10"), Some("2026-12-19"));
        assert_eq!(ten_days, Decimal::from(2_903_226));
        // Chưa vào làm, hoặc đã nghỉ từ tháng trước
        assert_eq!(amount(Some("2027-01-05"), None), Decimal::ZERO);
        assert_eq!(amount(None, Some("2026-11-30")), Decimal::ZERO);
    }
}
