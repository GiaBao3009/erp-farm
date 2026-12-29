use axum::{Json, extract::State};

use super::{
    model::{Advice, AdviceOptions, QuestionInput},
    service,
};
use crate::{error::AppError, shared::json::AppJson, state::AppState};

pub async fn options(State(state): State<AppState>) -> Result<Json<AdviceOptions>, AppError> {
    Ok(Json(service::options(&state.db, &state.ai).await?))
}

pub async fn ask(
    State(state): State<AppState>,
    AppJson(input): AppJson<QuestionInput>,
) -> Result<Json<Advice>, AppError> {
    Ok(Json(
        service::ask(&state.db, &state.ai, &state.weather, input).await?,
    ))
}
