mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Update, View},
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
}
