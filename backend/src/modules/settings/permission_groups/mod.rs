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
            SETTINGS_PERMISSION_GROUPS, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[SETTINGS_PERMISSION_GROUPS];

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/settings/permission-groups",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/settings/permission-groups/screens",
            guard(get(handler::list_screens), View, SCREENS),
        )
        .route(
            "/api/settings/permission-groups/{id}",
            guard(get(handler::get_by_id), View, SCREENS)
                .merge(guard(put(handler::update), Update, SCREENS))
                .merge(guard(delete(handler::remove), Delete, SCREENS)),
        )
}
