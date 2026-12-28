use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{
        FinishQuestion, PricingInput, StatusInput, WorkOrder, WorkOrderDetail, WorkOrderFilter,
    },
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
    Query(page): Query<PageQuery>,
    Query(filter): Query<WorkOrderFilter>,
) -> Result<Json<Page<WorkOrder>>, AppError> {
    Ok(Json(service::list(&state.db, &page, &filter).await?))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<WorkOrderDetail>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}

pub async fn set_pricing(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<PricingInput>,
) -> Result<StatusCode, AppError> {
    service::set_pricing(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn finish_question(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<FinishQuestion>, AppError> {
    Ok(Json(service::finish_question(&state.db, id).await?))
}

pub async fn change_status(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<StatusInput>,
) -> Result<Json<WorkOrder>, AppError> {
    let order = service::change_status(&state.db, &actor, id, input).await?;
    Ok(Json(order))
}
