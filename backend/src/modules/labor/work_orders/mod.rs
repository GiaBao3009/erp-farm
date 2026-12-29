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
            Action::{Update, View},
            LABOR_WORK_ORDERS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[LABOR_WORK_ORDERS];

// Việc được thêm, sửa, xóa ở module attendance. Ở đây chỉ xem và ghi tiền.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/labor/work-orders",
            guard(get(handler::list), View, SCREENS),
        )
        // Đầu thẻ Tiền công
        .route(
            "/api/labor/work-orders/wages",
            guard(get(handler::wages), View, SCREENS),
        )
        // Tiền khoán để hiện cạnh từng người ở trang Chấm công. Tổ trưởng không gọi được
        .route(
            "/api/labor/work-orders/open-amounts",
            guard(get(handler::open_amounts), View, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}",
            guard(get(handler::get_by_id), View, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}/pricing",
            guard(put(handler::set_pricing), Update, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}/status",
            guard(put(handler::change_status), Update, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}/finish-question",
            guard(get(handler::finish_question), Update, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}/payments",
            guard(post(handler::pay), Update, SCREENS),
        )
        .route(
            "/api/labor/work-orders/{id}/payments/{payment_id}",
            guard(delete(handler::remove_payment), Update, SCREENS),
        )
}
