pub mod capital;
pub mod expenses;
pub mod labor_costs;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(capital::router())
        .merge(expenses::router())
        .merge(labor_costs::router())
}
