pub mod farm;
pub mod labor;
pub mod overview;
pub mod settings;
pub mod warehouse;
pub mod weather;

use axum::Router;

use crate::state::AppState;

// Mỗi mảng khai báo ở đây bằng `pub mod` và `.merge(<mang>::router())`.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(farm::router())
        .merge(labor::router())
        .merge(overview::router())
        .merge(settings::router())
        .merge(warehouse::router())
        .merge(weather::router())
}
