use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    model::{Dashboard, LaborSummary},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, LABOR_ATTENDANCE, LABOR_WORK_ORDERS, WAREHOUSE_STOCK},
    },
    error::AppError,
    modules::{labor::attendance, warehouse::stock},
};

/// Biểu đồ số người: hôm nay và 13 ngày trước
const CHART_DAYS: i64 = 14;

pub async fn get(db: &PgPool, actor: &CurrentUser) -> Result<Dashboard, AppError> {
    let can_view = |code| actor.permissions.allows(code, Action::View);
    let date = repo::today(db).await?;

    let labor = if can_view(LABOR_ATTENDANCE.code) {
        let from = date - TimeDelta::days(CHART_DAYS - 1);
        Some(LaborSummary {
            today: attendance::service::day(db, date).await?,
            daily_counts: repo::list_daily_counts(db, from, date).await?,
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

    Ok(Dashboard {
        date,
        hills: repo::list_hills(db).await?,
        labor,
        payroll,
        low_supplies,
    })
}
