use axum::{Extension, Json, extract::State};

use super::{
    model::{Dashboard, History},
    service,
};
use crate::{auth::model::CurrentUser, error::AppError, state::AppState};

pub async fn get(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Dashboard>, AppError> {
    Ok(Json(
        service::get(&state.db, &actor, state.farm_location, state.arcgis_api_key).await?,
    ))
}

pub async fn history(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<History>, AppError> {
    Ok(Json(service::history(&state.db, &actor).await?))
}
