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
            FINANCE_EXPENSES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[FINANCE_EXPENSES];

/// Tổng chi phí của vườn và các khoản chi khác tự ghi.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/finance/expenses",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/finance/expenses/summary",
            guard(get(handler::summary), View, SCREENS),
        )
        .route(
            "/api/finance/expenses/{id}",
            guard(get(handler::get_by_id), View, SCREENS)
                .merge(guard(put(handler::update), Update, SCREENS))
                .merge(guard(delete(handler::remove), Delete, SCREENS)),
        )
}
