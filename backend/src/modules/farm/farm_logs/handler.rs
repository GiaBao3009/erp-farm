use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{FarmLog, FarmLogFilter, FarmLogInput, FarmLogOptions},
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
    Query(filter): Query<FarmLogFilter>,
) -> Result<Json<Page<FarmLog>>, AppError> {
    Ok(Json(service::list(&state.db, &filter, &page).await?))
}

pub async fn options(State(state): State<AppState>) -> Result<Json<FarmLogOptions>, AppError> {
    Ok(Json(service::options(&state.db).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<FarmLogInput>,
) -> Result<StatusCode, AppError> {
    service::create(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn cancel(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::cancel(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
