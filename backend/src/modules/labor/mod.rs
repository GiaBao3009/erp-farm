pub mod attendance;
pub mod salaries;
pub mod staff;
pub mod work_orders;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(attendance::router())
        .merge(salaries::router())
        .merge(staff::router())
        .merge(work_orders::router())
}
