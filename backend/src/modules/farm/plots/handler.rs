use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{HillInput, HillWithPlots, PlotsToday},
    service,
};
use crate::{auth::model::CurrentUser, error::AppError, shared::json::AppJson, state::AppState};

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<HillWithPlots>>, AppError> {
    Ok(Json(service::list(&state.db).await?))
}

pub async fn today(State(state): State<AppState>) -> Result<Json<PlotsToday>, AppError> {
    Ok(Json(service::today(&state.db).await?))
}

pub async fn create_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<HillInput>,
) -> Result<(StatusCode, Json<HillWithPlots>), AppError> {
    let hill = service::create_hill(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(hill)))
}

pub async fn update_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<HillInput>,
) -> Result<Json<HillWithPlots>, AppError> {
    Ok(Json(
        service::update_hill(&state.db, &actor, id, input).await?,
    ))
}

pub async fn remove_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_hill(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
