use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    model::{Incident, IncidentFilter, IncidentInput, OpenCount, PlotOption, ResolutionInput},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{
        json::AppJson,
        pagination::{Page, PageQuery},
        photo::jpeg_response,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
    Query(filter): Query<IncidentFilter>,
) -> Result<Json<Page<Incident>>, AppError> {
    Ok(Json(service::list(&state.db, &filter, &page).await?))
}

pub async fn open_count(State(state): State<AppState>) -> Result<Json<OpenCount>, AppError> {
    Ok(Json(service::open_count(&state.db).await?))
}

pub async fn plots(State(state): State<AppState>) -> Result<Json<Vec<PlotOption>>, AppError> {
    Ok(Json(service::plots(&state.db).await?))
}

pub async fn photo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(jpeg_response(service::photo(&state.db, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<IncidentInput>,
) -> Result<StatusCode, AppError> {
    service::create(&state, &actor, input).await?;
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

pub async fn set_resolved(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<ResolutionInput>,
) -> Result<StatusCode, AppError> {
    service::set_resolved(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
