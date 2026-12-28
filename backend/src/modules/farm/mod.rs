pub mod farm_logs;
pub mod guides;
pub mod plots;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(farm_logs::router())
        .merge(guides::router())
        .merge(plots::router())
}
