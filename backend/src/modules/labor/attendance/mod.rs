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
            LABOR_ATTENDANCE, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[LABOR_ATTENDANCE];

// Tổ trưởng dùng các API này: không API nào ở đây được trả về tiền.
pub fn router() -> Router<AppState> {
    Router::new()
        // Danh sách của một ngày, thêm người vào danh sách
        .route(
            "/api/labor/attendance",
            guard(get(handler::day), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/labor/attendance/options",
            guard(get(handler::options), View, SCREENS),
        )
        // Ảnh kèm theo việc
        .route(
            "/api/labor/attendance/photos/{id}",
            guard(get(handler::photo), View, SCREENS),
        )
        // Việc của một người
        .route(
            "/api/labor/attendance/{id}",
            guard(get(handler::get_by_id), View, SCREENS)
                .merge(guard(put(handler::update), Update, SCREENS))
                .merge(guard(delete(handler::remove), Delete, SCREENS)),
        )
        .route(
            "/api/labor/attendance/{id}/done",
            guard(put(handler::set_done), Update, SCREENS),
        )
        // Bấm nhầm Vào làm
        .route(
            "/api/labor/attendance/{id}/start",
            guard(delete(handler::undo_start), Update, SCREENS),
        )
        .route(
            "/api/labor/attendance/{id}/finish-question",
            guard(get(handler::finish_question), Update, SCREENS),
        )
        // Giờ vào, giờ về
        .route(
            "/api/labor/attendance/entries",
            guard(post(handler::check_in), Create, SCREENS),
        )
        .route(
            "/api/labor/attendance/entries/check-out",
            guard(put(handler::check_out), Update, SCREENS),
        )
        .route(
            "/api/labor/attendance/entries/{id}",
            guard(put(handler::update_entry), Update, SCREENS).merge(guard(
                delete(handler::remove_entry),
                Delete,
                SCREENS,
            )),
        )
        // Tên thợ
        .route(
            "/api/labor/attendance/workers",
            guard(get(handler::list_workers), View, SCREENS),
        )
        .route(
            "/api/labor/attendance/workers/{id}",
            guard(put(handler::update_worker), Update, SCREENS),
        )
}
