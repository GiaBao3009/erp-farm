pub mod ai_models;
pub mod permission_groups;
pub mod users;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(ai_models::router())
        .merge(users::router())
        .merge(permission_groups::router())
}
