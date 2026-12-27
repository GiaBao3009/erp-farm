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
            SETTINGS_PERMISSION_GROUPS, SETTINGS_USERS,
        },
    },
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/settings/users",
            // Màn hình nhóm quyền cũng cần danh sách này để chọn người vào nhóm
            guard(
                get(handler::list),
                View,
                &[SETTINGS_USERS, SETTINGS_PERMISSION_GROUPS],
            )
            .merge(guard(post(handler::create), Create, &[SETTINGS_USERS])),
        )
        .route(
            "/api/settings/users/{id}",
            guard(get(handler::get_by_id), View, &[SETTINGS_USERS]).merge(guard(
                put(handler::update),
                Update,
                &[SETTINGS_USERS],
            )),
        )
        .route(
            "/api/settings/users/{id}/reset-password",
            guard(post(handler::reset_password), Update, &[SETTINGS_USERS]),
        )
}
