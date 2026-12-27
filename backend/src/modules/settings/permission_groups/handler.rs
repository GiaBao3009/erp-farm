use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{PermissionGroup, PermissionGroupInput, PermissionGroupSummary},
    service,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{SCREENS, Screen},
    },
    error::AppError,
    shared::{json::AppJson, pagination::PageQuery},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Vec<PermissionGroupSummary>>, AppError> {
    Ok(Json(service::list(&state.db, &page).await?))
}

/// Danh sách màn hình và quyền có thể cấp, để vẽ bảng tick quyền.
pub async fn list_screens() -> Json<&'static [Screen]> {
    Json(SCREENS)
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PermissionGroup>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<PermissionGroupInput>,
) -> Result<(StatusCode, Json<PermissionGroup>), AppError> {
    let group = service::create(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(group)))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<PermissionGroupInput>,
) -> Result<Json<PermissionGroup>, AppError> {
    Ok(Json(service::update(&state.db, &actor, id, input).await?))
}

pub async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
