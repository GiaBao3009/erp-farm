pub mod auth;
pub mod config;
pub mod error;
mod health;
pub mod modules;
pub mod push;
pub mod shared;
pub mod state;

use axum::{Router, middleware::from_fn_with_state, routing::get};
use tower_http::trace::TraceLayer;

use crate::{auth::guard::authenticate, error::AppError, state::AppState};

pub fn app(state: AppState) -> Router {
    // Mọi API nghiệp vụ nằm sau lớp kiểm tra đăng nhập
    let private = Router::new()
        .merge(auth::private_router())
        .merge(push::router())
        .merge(modules::router())
        .route_layer(from_fn_with_state(state.clone(), authenticate));

    Router::new()
        .route("/api/health", get(health::check))
        .merge(auth::public_router())
        .merge(private)
        .fallback(|| async { AppError::NotFound })
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
