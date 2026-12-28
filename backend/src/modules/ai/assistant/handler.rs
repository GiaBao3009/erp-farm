use axum::{Extension, Json, extract::State, http::StatusCode};

use super::{
    model::{AssistantOptions, BillInput, Draft, DraftInput, LabelDraft, LabelInput},
    service,
};
use crate::{auth::model::CurrentUser, error::AppError, shared::json::AppJson, state::AppState};

pub async fn options(State(state): State<AppState>) -> Result<Json<AssistantOptions>, AppError> {
    Ok(Json(service::options(&state.db, &state.ai).await?))
}

pub async fn draft(
    State(state): State<AppState>,
    AppJson(input): AppJson<DraftInput>,
) -> Result<Json<Draft>, AppError> {
    Ok(Json(service::draft(&state.db, &state.ai, input).await?))
}

pub async fn read_label(
    State(state): State<AppState>,
    AppJson(input): AppJson<LabelInput>,
) -> Result<Json<LabelDraft>, AppError> {
    Ok(Json(service::label(&state.db, &state.ai, input).await?))
}

pub async fn save_bill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<BillInput>,
) -> Result<StatusCode, AppError> {
    service::save_bill(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}
