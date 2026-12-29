pub mod advice;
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
            FARM_GUIDES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FARM_GUIDES];

/// Cẩm nang: mỗi đồi đang ở giai đoạn nào và nên làm việc gì.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/farm/guides", guard(get(handler::get), View, SCREENS))
        // Hỏi AI không ghi gì nên chỉ cần quyền Xem
        .route(
            "/api/farm/guides/advice",
            guard(
                get(advice::handler::options).post(advice::handler::ask),
                View,
                SCREENS,
            ),
        )
        .route(
            "/api/farm/guides/hills/{hill_id}",
            guard(put(handler::set_stage), Update, SCREENS),
        )
        .route(
            "/api/farm/guides/tasks",
            guard(post(handler::create_task), Create, SCREENS),
        )
        .route(
            "/api/farm/guides/tasks/{id}",
            guard(put(handler::update_task), Update, SCREENS).merge(guard(
                delete(handler::remove_task),
                Delete,
                SCREENS,
            )),
        )
}
