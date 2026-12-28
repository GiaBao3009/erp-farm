//! Tin tự hiện trên điện thoại (Web Push), kể cả khi app đang đóng.
//! Đi theo tài khoản và từng máy như `auth`, không thuộc màn hình nào.

pub mod client;
pub mod crypto;
mod handler;
mod model;
mod repo;
pub mod service;

use axum::{Router, routing::get};

use crate::state::AppState;

/// Cần đăng nhập. Quyền xem Sự cố kiểm tra trong `service`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/push",
        get(handler::status)
            .put(handler::enable)
            .delete(handler::disable),
    )
}
