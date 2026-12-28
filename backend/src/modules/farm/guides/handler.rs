use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{Guide, HillStageInput, Task, TaskInput},
    service,
};
use crate::{auth::model::CurrentUser, error::AppError, shared::json::AppJson, state::AppState};

pub async fn get(State(state): State<AppState>) -> Result<Json<Guide>, AppError> {
    Ok(Json(service::get(&state.db).await?))
}

pub async fn set_stage(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(hill_id): Path<Uuid>,
    AppJson(input): AppJson<HillStageInput>,
) -> Result<StatusCode, AppError> {
    service::set_stage(&state.db, &actor, hill_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_task(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<TaskInput>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    let task = service::create_task(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

pub async fn update_task(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<TaskInput>,
) -> Result<Json<Task>, AppError> {
    Ok(Json(
        service::update_task(&state.db, &actor, id, input).await?,
    ))
}

pub async fn remove_task(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_task(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
