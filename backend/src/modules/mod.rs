pub mod ai;
pub mod capital;
pub mod farm;
pub mod finance;
pub mod incidents;
pub mod labor;
pub mod overview;
pub mod pests;
pub mod settings;
pub mod warehouse;
pub mod weather;

use axum::Router;

use crate::state::AppState;

// Mỗi mảng khai báo ở đây bằng `pub mod` và `.merge(<mang>::router())`.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(ai::router())
        .merge(capital::router())
        .merge(farm::router())
        .merge(finance::router())
        .merge(incidents::router())
        .merge(labor::router())
        .merge(overview::router())
        .merge(pests::router())
        .merge(settings::router())
        .merge(warehouse::router())
        .merge(weather::router())
}
