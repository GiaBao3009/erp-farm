mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, Update, View},
            FARM_PLOTS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FARM_PLOTS];

/// Module gồm cả đồi và lô: danh sách trả về đồi kèm các lô của nó.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/farm/plots",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create_plot),
                Create,
                SCREENS,
            )),
        )
        // Hôm nay ai đang làm gì ở từng lô, không có tiền
        .route(
            "/api/farm/plots/today",
            guard(get(handler::today), View, SCREENS),
        )
        .route(
            "/api/farm/plots/{id}",
            guard(put(handler::update_plot), Update, SCREENS).merge(guard(
                delete(handler::remove_plot),
                Delete,
                SCREENS,
            )),
        )
        .route(
            "/api/farm/plots/hills",
            guard(post(handler::create_hill), Create, SCREENS),
        )
        .route(
            "/api/farm/plots/hills/{id}",
            guard(put(handler::update_hill), Update, SCREENS).merge(guard(
                delete(handler::remove_hill),
                Delete,
                SCREENS,
            )),
        )
}
