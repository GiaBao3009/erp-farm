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
            LABOR_SALARIES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[LABOR_SALARIES];

/// Lương của nhân sự làm thường xuyên. Có tiền nên tách quyền khỏi màn hình chấm công.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/labor/salaries",
            guard(get(handler::report), View, SCREENS),
        )
        .route(
            "/api/labor/salaries/{staff_id}/rate",
            guard(put(handler::set_rate), Update, SCREENS),
        )
        .route(
            "/api/labor/salaries/{staff_id}/payment",
            guard(post(handler::pay), Create, SCREENS).merge(guard(
                delete(handler::cancel),
                Delete,
                SCREENS,
            )),
        )
}
