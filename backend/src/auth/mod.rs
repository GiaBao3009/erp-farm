pub mod guard;
mod handler;
pub mod model;
pub mod password;
pub mod permission;
mod repo;
pub mod screen;
pub mod service;

pub use repo::{delete_user_sessions, update_password};

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

/// Không cần đăng nhập.
pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/login", post(handler::login))
        .route("/api/auth/logout", post(handler::logout))
}

/// Cần đăng nhập, không cần quyền màn hình nào.
pub fn private_router() -> Router<AppState> {
    Router::new()
        .route("/api/auth/me", get(handler::me))
        .route("/api/auth/change-password", post(handler::change_password))
}
