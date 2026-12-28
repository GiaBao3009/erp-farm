use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{PayInput, Rate, SalaryReport},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{json::AppJson, month::MonthQuery},
    state::AppState,
};

pub async fn report(
    State(state): State<AppState>,
    Query(query): Query<MonthQuery>,
) -> Result<Json<SalaryReport>, AppError> {
    Ok(Json(service::report(&state.db, query.month).await?))
}

pub async fn set_rate(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(staff_id): Path<Uuid>,
    AppJson(input): AppJson<Rate>,
) -> Result<StatusCode, AppError> {
    service::set_rate(&state.db, &actor, staff_id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn pay(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(staff_id): Path<Uuid>,
    AppJson(input): AppJson<PayInput>,
) -> Result<StatusCode, AppError> {
    service::pay(&state.db, &actor, staff_id, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn cancel(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(staff_id): Path<Uuid>,
    Query(query): Query<MonthQuery>,
) -> Result<StatusCode, AppError> {
    service::cancel(&state.db, &actor, staff_id, query.month).await?;
    Ok(StatusCode::NO_CONTENT)
}
