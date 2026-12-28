use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::{
    model::{AiModelInput, AiSettings, AiTask},
    service,
};
use crate::{auth::model::CurrentUser, error::AppError, shared::json::AppJson, state::AppState};

pub async fn get(State(state): State<AppState>) -> Result<Json<AiSettings>, AppError> {
    Ok(Json(service::get(&state.db, &state.ai).await?))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(task): Path<AiTask>,
    AppJson(input): AppJson<AiModelInput>,
) -> Result<StatusCode, AppError> {
    service::update(&state.db, &actor, task, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
