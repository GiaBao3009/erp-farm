use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    model::{
        IssueInput, MoaIngredient, Movement, PlotOption, ReceiptInput, StockOverview, Supply,
        SupplyInput,
    },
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

pub async fn overview(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<StockOverview>, AppError> {
    Ok(Json(service::overview(&state.db, &actor).await?))
}

pub async fn create_supply(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<SupplyInput>,
) -> Result<(StatusCode, Json<Supply>), AppError> {
    let supply = service::create_supply(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(supply)))
}

pub async fn update_supply(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<SupplyInput>,
) -> Result<Json<Supply>, AppError> {
    Ok(Json(
        service::update_supply(&state.db, &actor, id, input).await?,
    ))
}

pub async fn remove_supply(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_supply(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn photo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(jpeg_response(service::photo(&state.db, id).await?))
}

pub async fn moa_ingredients(
    State(state): State<AppState>,
) -> Result<Json<Vec<MoaIngredient>>, AppError> {
    Ok(Json(service::moa_ingredients(&state.db).await?))
}

pub async fn list_plots(State(state): State<AppState>) -> Result<Json<Vec<PlotOption>>, AppError> {
    Ok(Json(service::list_plots(&state.db).await?))
}

pub async fn receive(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<ReceiptInput>,
) -> Result<StatusCode, AppError> {
    service::receive(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn issue(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<IssueInput>,
) -> Result<StatusCode, AppError> {
    service::issue(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn list_movements(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<Movement>>, AppError> {
    Ok(Json(
        service::list_movements(&state.db, &actor, &page).await?,
    ))
}

pub async fn reverse(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::reverse(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
