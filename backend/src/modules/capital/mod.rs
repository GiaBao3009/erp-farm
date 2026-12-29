pub mod ledger;
pub mod payables;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(ledger::router())
        .merge(payables::router())
}
