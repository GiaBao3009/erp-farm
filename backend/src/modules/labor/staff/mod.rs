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
            LABOR_STAFF, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[LABOR_STAFF];

/// Nhân sự làm thường xuyên: chấm cả ngày, nửa ngày, nghỉ. Không API nào ở đây trả về tiền.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/labor/staff",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/labor/staff/{id}",
            guard(put(handler::update), Update, SCREENS),
        )
        .route(
            "/api/labor/staff/{id}/days",
            guard(put(handler::mark_day), Update, SCREENS),
        )
        // Nghỉ hẳn, làm lại. Đổi tới lương nên cần quyền Xóa, người chỉ chấm công không bấm được
        .route(
            "/api/labor/staff/{id}/left",
            guard(put(handler::set_left), Delete, SCREENS),
        )
        // Trong ngày ở lô nào, làm gì. Là một phần của chấm công nên dùng quyền Sửa
        .route(
            "/api/labor/staff/plots",
            guard(get(handler::list_plots), View, SCREENS),
        )
        .route(
            "/api/labor/staff/{id}/works",
            guard(post(handler::add_work), Update, SCREENS),
        )
        .route(
            "/api/labor/staff/{id}/works/{work_id}",
            guard(delete(handler::remove_work), Update, SCREENS),
        )
}
