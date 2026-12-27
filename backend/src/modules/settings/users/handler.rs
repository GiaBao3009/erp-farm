use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{
    model::{CreateUserInput, ResetPasswordInput, UpdateUserInput, User},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{json::AppJson, pagination::PageQuery},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Vec<User>>, AppError> {
    Ok(Json(service::list(&state.db, &page).await?))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CreateUserInput>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let user = service::create(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<UpdateUserInput>,
) -> Result<Json<User>, AppError> {
    Ok(Json(service::update(&state.db, &actor, id, input).await?))
}

pub async fn reset_password(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<ResetPasswordInput>,
) -> Result<StatusCode, AppError> {
    service::reset_password(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}
