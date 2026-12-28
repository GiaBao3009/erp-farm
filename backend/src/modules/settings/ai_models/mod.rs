mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{get, put},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Update, View},
            SETTINGS_AI_MODELS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[SETTINGS_AI_MODELS];

/// Chọn model AI cho từng loại việc.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/settings/ai-models",
            guard(get(handler::get), View, SCREENS),
        )
        .route(
            "/api/settings/ai-models/{task}",
            guard(put(handler::update), Update, SCREENS),
        )
}
