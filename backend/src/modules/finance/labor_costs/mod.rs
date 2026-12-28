mod handler;

use axum::{Router, routing::get};

use crate::{
    auth::{
        guard::guard,
        screen::{Action::View, FINANCE_LABOR_COSTS, Screen},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FINANCE_LABOR_COSTS];

/// Báo cáo nhân công theo tháng. Số liệu của module labor/work_orders, ở đây chỉ có đường dẫn.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/finance/labor-costs",
        guard(get(handler::list), View, SCREENS),
    )
}
