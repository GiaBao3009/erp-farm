mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{get, post},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, View},
            FARM_FARM_LOGS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FARM_FARM_LOGS];

/// Nhật ký canh tác. Ghi nhật ký có dùng vật tư thì tự xuất kho.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/farm/farm-logs",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/farm/farm-logs/options",
            guard(get(handler::options), View, SCREENS),
        )
        .route(
            "/api/farm/farm-logs/{id}/cancellation",
            guard(post(handler::cancel), Delete, SCREENS),
        )
}
