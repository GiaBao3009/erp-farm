use std::sync::Arc;

use rust_decimal::Decimal;
use sqlx::PgPool;

use super::{
    model::{Dashboard, History, LaborSummary},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{
            Action, CAPITAL_LEDGER, CAPITAL_PAYABLES, FARM_FARM_LOGS, FARM_GUIDES,
            INCIDENTS_REPORTS, LABOR_ATTENDANCE, LABOR_WORK_ORDERS, WAREHOUSE_STOCK,
        },
    },
    error::AppError,
    modules::{
        capital::{ledger, payables},
        farm::{farm_logs, guides},
        incidents::reports,
        labor::attendance,
        warehouse::stock,
        weather::forecast::client::Location,
    },
};

/// Hy chốt ngày 29/12/2026: nhắc trước hạn trả 30 ngày, còn 7 ngày thì nhắc gấp (FE tô màu).
const DUE_NOTICE_DAYS: i32 = 30;

/// Pop-up chỉ cần những dòng mới nhất, xem đủ thì mở đúng menu.
const NOTICE_LIMIT: i64 = 20;
const TIMELINE_LIMIT: i64 = 50;

pub async fn get(
    db: &PgPool,
    actor: &CurrentUser,
    location: Option<Location>,
    imagery_key: Option<Arc<str>>,
) -> Result<Dashboard, AppError> {
    let can_view = |code| actor.permissions.allows(code, Action::View);
    let date = repo::today(db).await?;

    let labor = if can_view(LABOR_ATTENDANCE.code) {
        Some(LaborSummary {
            people_count: repo::count_people(db, date).await?,
            today: attendance::service::day(db, Some(date)).await?,
        })
    } else {
        None
    };
    let payroll = if can_view(LABOR_WORK_ORDERS.code) {
        Some(repo::count_payroll(db).await?)
    } else {
        None
    };
    let low_supplies = if can_view(WAREHOUSE_STOCK.code) {
        Some(stock::service::list_low(db).await?)
    } else {
        None
    };

    let (suggestions, weekly_advice_count) = if can_view(FARM_GUIDES.code) {
        (
            Some(guides::service::suggestions(db).await?),
            Some(guides::advice::service::weekly_count(db, date).await?),
        )
    } else {
        (None, None)
    };

    let open_incidents = if can_view(INCIDENTS_REPORTS.code) {
        Some(reports::service::list_open(db, NOTICE_LIMIT).await?)
    } else {
        None
    };
    let quarantines = if can_view(FARM_FARM_LOGS.code) {
        Some(farm_logs::service::quarantines(db, date).await?)
    } else {
        None
    };

    let is_due = |left: Decimal, days_left: Option<i32>| {
        !left.is_zero() && days_left.is_some_and(|days| days <= DUE_NOTICE_DAYS)
    };
    let loans_due = if can_view(CAPITAL_LEDGER.code) {
        let mut loans = ledger::service::loans(db).await?;
        loans.retain(|loan| is_due(loan.left, loan.days_left));
        Some(loans)
    } else {
        None
    };
    let payables_due = if can_view(CAPITAL_PAYABLES.code) {
        let mut payables = payables::service::list(db).await?;
        payables.retain(|payable| is_due(payable.left, payable.days_left));
        Some(payables)
    } else {
        None
    };

    Ok(Dashboard {
        date,
        hills: repo::list_hills(db).await?,
        location,
        imagery_key,
        labor,
        payroll,
        low_supplies,
        suggestions,
        weekly_advice_count,
        open_incidents,
        quarantines,
        loans_due,
        payables_due,
    })
}

pub async fn history(db: &PgPool, actor: &CurrentUser) -> Result<History, AppError> {
    if !actor.permissions.allows(FARM_FARM_LOGS.code, Action::View) {
        return Err(AppError::Forbidden("Bạn chưa được xem Nhật ký canh tác"));
    }
    let date = repo::today(db).await?;
    Ok(History {
        date,
        recent: farm_logs::service::recent(db, date).await?,
        timeline: farm_logs::service::timeline(db, TIMELINE_LIMIT).await?,
    })
}
