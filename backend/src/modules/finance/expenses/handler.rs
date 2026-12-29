use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{Expense, ExpenseInput, ExpenseSummary},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{
        json::AppJson,
        pagination::{Page, PageQuery},
        period::Period,
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(period): Query<Period>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<Expense>>, AppError> {
    Ok(Json(service::list(&state.db, period, &page).await?))
}

pub async fn summary(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Query(period): Query<Period>,
) -> Result<Json<ExpenseSummary>, AppError> {
    Ok(Json(service::summary(&state.db, &actor, period).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<ExpenseInput>,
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

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<ExpenseInput>,
) -> Result<StatusCode, AppError> {
    service::update(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ExpenseInput>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}
