pub mod expenses;
pub mod labor_costs;
pub mod supply_costs;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(expenses::router())
        .merge(labor_costs::router())
        .merge(supply_costs::router())
}
