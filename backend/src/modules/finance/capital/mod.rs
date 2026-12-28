mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, View},
            FINANCE_CAPITAL, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FINANCE_CAPITAL];

/// Sổ thu chi vốn: góp vốn, vay, lãi, đầu tư, tiền gửi, tạm ứng.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/finance/capital",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/finance/capital/summary",
            guard(get(handler::summary), View, SCREENS),
        )
        .route(
            "/api/finance/capital/{id}",
            guard(delete(handler::remove), Delete, SCREENS),
        )
}
