mod handler;
pub mod model;
mod prompt;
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
            PESTS_DIAGNOSES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[PESTS_DIAGNOSES];

/// Ảnh sâu bệnh: chụp, lưu, hỏi AI nghi bệnh gì, ghi bệnh thật, ghi kết quả xử lý.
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
            "/api/pests/diagnoses/summary",
            guard(get(handler::summary), View, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/successes",
            guard(get(handler::successes), View, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}",
            guard(delete(handler::remove), Delete, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/photo",
            guard(get(handler::photo), View, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/guesses",
            guard(post(handler::ask), Create, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/disease",
            guard(put(handler::verify), Update, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/outcome",
            guard(put(handler::save_outcome), Update, SCREENS),
        )
        .route(
            "/api/pests/diagnoses/{id}/medicines",
            guard(get(handler::medicines), View, SCREENS),
        )
}
