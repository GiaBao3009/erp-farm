mod handler;

use axum::{Router, routing::get};

use crate::{
    auth::{
        guard::guard,
        screen::{Action::View, FINANCE_SUPPLY_COSTS, Screen},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FINANCE_SUPPLY_COSTS];

/// Vật tư đã mua, đã dùng theo tháng. Số liệu của module warehouse/stock, ở đây chỉ có đường dẫn.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/finance/supply-costs",
        guard(get(handler::list), View, SCREENS),
    )
}
