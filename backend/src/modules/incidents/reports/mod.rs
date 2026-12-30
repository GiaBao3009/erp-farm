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
            INCIDENTS_REPORTS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[INCIDENTS_REPORTS];

/// Sổ sự cố: báo, xem lại, đánh dấu đã xử lý.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/incidents/reports",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/incidents/reports/open-count",
            guard(get(handler::open_count), View, SCREENS),
        )
        .route(
            "/api/incidents/reports/plots",
            guard(get(handler::plots), View, SCREENS),
        )
        .route(
            "/api/incidents/reports/{id}",
            guard(delete(handler::remove), Delete, SCREENS),
        )
        .route(
            "/api/incidents/reports/{id}/photo",
            guard(get(handler::photo), View, SCREENS),
        )
        .route(
            "/api/incidents/reports/{id}/resolution",
            guard(put(handler::set_resolved), Update, SCREENS),
        )
}
