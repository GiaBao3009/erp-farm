mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{
    Router,
    routing::{delete, get, post},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, View},
            PESTS_DIAGNOSES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[PESTS_DIAGNOSES];

/// Ảnh sâu bệnh: chụp, lưu, xem lại.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/pests/diagnoses",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/pests/diagnoses/plots",
            guard(get(handler::plots), View, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}",
            guard(delete(handler::remove), Delete, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/photo",
            guard(get(handler::photo), View, SCREENS),
        )
}
