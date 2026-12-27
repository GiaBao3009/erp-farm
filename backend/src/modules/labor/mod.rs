pub mod attendance;
pub mod work_orders;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(attendance::router())
        .merge(work_orders::router())
}
