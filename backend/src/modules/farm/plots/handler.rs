use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    model::{HillInput, HillSummary, HillWithPlots, PlotsToday, TreeBook, TreeChangeInput},
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{json::AppJson, photo::jpeg_response},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<HillSummary>>, AppError> {
    Ok(Json(service::list(&state.db, &actor).await?))
}

pub async fn today(State(state): State<AppState>) -> Result<Json<PlotsToday>, AppError> {
    Ok(Json(service::today(&state.db).await?))
}

pub async fn create_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<HillInput>,
) -> Result<(StatusCode, Json<HillWithPlots>), AppError> {
    let hill = service::create_hill(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(hill)))
}

pub async fn update_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<HillInput>,
) -> Result<Json<HillWithPlots>, AppError> {
    Ok(Json(
        service::update_hill(&state.db, &actor, id, input).await?,
    ))
}

pub async fn remove_hill(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_hill(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn trees(
    State(state): State<AppState>,
    Path(plot_id): Path<Uuid>,
) -> Result<Json<TreeBook>, AppError> {
    Ok(Json(service::trees(&state.db, plot_id).await?))
}

pub async fn tree_photo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(jpeg_response(service::tree_photo(&state.db, id).await?))
}

pub async fn add_tree_change(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<TreeChangeInput>,
) -> Result<StatusCode, AppError> {
    service::add_tree_change(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn remove_tree_change(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_tree_change(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
