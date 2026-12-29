mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, Update, View},
            CAPITAL_PAYABLES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[CAPITAL_PAYABLES];

/// Khoản còn phải trả: tiền đất, tài sản, vật tư mua chịu, việc khác. Trả nhiều đợt được.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/capital/payables",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/capital/payables/{id}",
            guard(put(handler::update), Update, SCREENS).merge(guard(
                axum::routing::delete(handler::remove),
                Delete,
                SCREENS,
            )),
        )
        .route(
            "/api/capital/payables/{id}/payments",
            guard(post(handler::pay), Create, SCREENS),
        )
}
