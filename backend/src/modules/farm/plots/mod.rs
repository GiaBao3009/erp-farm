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

/// Mỗi đồi có một lô ngầm. Danh sách trả về kèm lô vì việc, nhật ký, kho gắn theo mã lô.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/farm/plots", guard(get(handler::list), View, SCREENS))
        // Hôm nay ai đang làm gì ở từng đồi, không có tiền
        .route(
            "/api/farm/plots/today",
            guard(get(handler::today), View, SCREENS),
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
        // Sổ cây: cây chết, trồng dặm
        .route(
            "/api/farm/plots/{plot_id}/trees",
            guard(get(handler::trees), View, SCREENS),
        )
        .route(
            "/api/farm/plots/tree-changes",
            guard(post(handler::add_tree_change), Create, SCREENS),
        )
        .route(
            "/api/farm/plots/tree-changes/{id}",
            guard(delete(handler::remove_tree_change), Delete, SCREENS),
        )
        .route(
            "/api/farm/plots/tree-changes/{id}/photo",
            guard(get(handler::tree_photo), View, SCREENS),
        )
}
