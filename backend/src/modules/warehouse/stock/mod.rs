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
            FARM_FARM_LOGS, LABOR_ATTENDANCE, LABOR_WORK_ORDERS, Screen, WAREHOUSE_STOCK,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[WAREHOUSE_STOCK];
/// Ảnh vật tư còn hiện ở nơi chọn vật tư để dùng.
const PHOTO_SCREENS: &[Screen] = &[
    WAREHOUSE_STOCK,
    FARM_FARM_LOGS,
    LABOR_ATTENDANCE,
    LABOR_WORK_ORDERS,
];

/// Kho vật tư: danh mục, số còn lại, nhập kho, xuất dùng, sổ kho.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/warehouse/stock",
            guard(get(handler::overview), View, SCREENS),
        )
        .route(
            "/api/warehouse/stock/supplies",
            guard(post(handler::create_supply), Create, SCREENS),
        )
        .route(
            "/api/warehouse/stock/supplies/{id}",
            guard(put(handler::update_supply), Update, SCREENS).merge(guard(
                delete(handler::remove_supply),
                Delete,
                SCREENS,
            )),
        )
        .route(
            "/api/warehouse/stock/supplies/{id}/photo",
            guard(get(handler::photo), View, PHOTO_SCREENS),
        )
        .route(
            "/api/warehouse/stock/moa-ingredients",
            guard(get(handler::moa_ingredients), View, SCREENS),
        )
        .route(
            "/api/warehouse/stock/plots",
            guard(get(handler::list_plots), View, SCREENS),
        )
        .route(
            "/api/warehouse/stock/receipts",
            guard(post(handler::receive), Create, SCREENS),
        )
        .route(
            "/api/warehouse/stock/issues",
            guard(post(handler::issue), Create, SCREENS),
        )
        .route(
            "/api/warehouse/stock/movements",
            guard(get(handler::list_movements), View, SCREENS),
        )
        .route(
            "/api/warehouse/stock/movements/{id}/reversal",
            guard(post(handler::reverse), Delete, SCREENS),
        )
}
