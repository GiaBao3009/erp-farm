mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{Router, routing::get};

use crate::{
    auth::{
        guard::guard,
        screen::{Action::View, OVERVIEW_DASHBOARD, Screen},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[OVERVIEW_DASHBOARD];

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/overview/dashboard",
            guard(get(handler::get), View, SCREENS),
        )
        .route(
            "/api/overview/dashboard/history",
            guard(get(handler::history), View, SCREENS),
        )
}
