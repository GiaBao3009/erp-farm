pub mod client;
mod handler;
pub mod model;
mod parse;

use axum::{Router, routing::get};

use crate::{
    auth::{
        guard::guard,
        screen::{Action::View, OVERVIEW_DASHBOARD, Screen, WEATHER_FORECAST},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[WEATHER_FORECAST, OVERVIEW_DASHBOARD];

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/weather/forecast",
        guard(get(handler::get), View, SCREENS),
    )
}
