use axum::{
    Extension, Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use uuid::Uuid;

use super::{
    model::{PushStatus, SubscriptionInput},
    service,
};
use crate::{
    auth::{self, guard::session_token, model::CurrentUser},
    error::AppError,
    shared::json::AppJson,
    state::AppState,
};

pub async fn status(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
) -> Result<Json<PushStatus>, AppError> {
    let session_id = session_id(&state, &headers).await?;
    Ok(Json(service::status(&state.db, &user, session_id).await?))
}

pub async fn enable(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    headers: HeaderMap,
    AppJson(input): AppJson<SubscriptionInput>,
) -> Result<StatusCode, AppError> {
    let session_id = session_id(&state, &headers).await?;
    service::enable(&state, &user, session_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn disable(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let session_id = session_id(&state, &headers).await?;
    service::disable(&state.db, session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn session_id(state: &AppState, headers: &HeaderMap) -> Result<Uuid, AppError> {
    let token = session_token(headers).ok_or(AppError::Unauthorized)?;
    auth::service::find_session_id(&state.db, token)
        .await?
        .ok_or(AppError::Unauthorized)
}
