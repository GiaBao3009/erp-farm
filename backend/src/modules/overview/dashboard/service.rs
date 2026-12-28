use sqlx::PgPool;

use super::{
    model::{Dashboard, LaborSummary},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, FARM_GUIDES, LABOR_ATTENDANCE, LABOR_WORK_ORDERS, WAREHOUSE_STOCK},
    },
    error::AppError,
    modules::{
        farm::guides, labor::attendance, warehouse::stock, weather::forecast::client::Location,
    },
};

pub async fn get(
    db: &PgPool,
    actor: &CurrentUser,
    location: Option<Location>,
) -> Result<Dashboard, AppError> {
    let can_view = |code| actor.permissions.allows(code, Action::View);
    let date = repo::today(db).await?;

    let labor = if can_view(LABOR_ATTENDANCE.code) {
        Some(LaborSummary {
            today: attendance::service::day(db, date).await?,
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

    let suggestions = if can_view(FARM_GUIDES.code) {
        Some(guides::service::suggestions(db).await?)
    } else {
        None
    };

    Ok(Dashboard {
        date,
        hills: repo::list_hills(db).await?,
        location,
        labor,
        payroll,
        low_supplies,
        suggestions,
    })
}
