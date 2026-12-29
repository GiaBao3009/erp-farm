use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{DayInput, LeftInput, PlotOption, StaffInput, StaffMonth, WorkInput},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{json::AppJson, month::MonthQuery},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<MonthQuery>,
) -> Result<Json<Vec<StaffMonth>>, AppError> {
    Ok(Json(service::list(&state.db, query.month).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<StaffInput>,
) -> Result<StatusCode, AppError> {
    service::create(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<StaffInput>,
) -> Result<StatusCode, AppError> {
    service::update(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_left(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<LeftInput>,
) -> Result<StatusCode, AppError> {
    service::set_left(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn mark_day(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<DayInput>,
) -> Result<StatusCode, AppError> {
    service::mark_day(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_plots(State(state): State<AppState>) -> Result<Json<Vec<PlotOption>>, AppError> {
    Ok(Json(service::list_plots(&state.db).await?))
}

pub async fn add_work(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<WorkInput>,
) -> Result<StatusCode, AppError> {
    service::add_work(&state.db, &actor, id, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn remove_work(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path((id, work_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    service::remove_work(&state.db, &actor, id, work_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
