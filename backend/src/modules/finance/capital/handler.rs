use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{CapitalEntry, CapitalFilter, CapitalInput, CapitalSummary},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{
        json::AppJson,
        pagination::{Page, PageQuery},
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(filter): Query<CapitalFilter>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<CapitalEntry>>, AppError> {
    Ok(Json(service::list(&state.db, &filter, &page).await?))
}

pub async fn summary(State(state): State<AppState>) -> Result<Json<CapitalSummary>, AppError> {
    Ok(Json(service::summary(&state.db).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CapitalInput>,
) -> Result<StatusCode, AppError> {
    service::create(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
