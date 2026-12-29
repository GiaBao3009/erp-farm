use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    import,
    model::{
        BookFilter, BookLine, CapitalInput, CapitalSummary, ImportInput, ImportPreview, Loan,
        MonthFlow,
    },
    report, service,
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
    Extension(actor): Extension<CurrentUser>,
    Query(period): Query<Period>,
    Query(filter): Query<BookFilter>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<BookLine>>, AppError> {
    let book = service::book(&state.db, &actor, period, &filter, &page).await?;
    Ok(Json(book))
}

pub async fn summary(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<CapitalSummary>, AppError> {
    service::check_can_view(&actor)?;
    Ok(Json(service::summary(&state.db).await?))
}

pub async fn month(
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Result<Json<MonthFlow>, AppError> {
    Ok(Json(service::month(&state.db, period).await?))
}

pub async fn export(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Query(period): Query<Period>,
) -> Result<impl IntoResponse, AppError> {
    let file = report::build(&state.db, &actor, period).await?;
    let headers = [
        (
            header::CONTENT_TYPE,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ),
        (header::CACHE_CONTROL, "private, no-store"),
    ];
    Ok((headers, file))
}

pub async fn preview_import(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<ImportInput>,
) -> Result<Json<ImportPreview>, AppError> {
    Ok(Json(import::preview(&state.db, &actor, input).await?))
}

pub async fn save_import(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<ImportInput>,
) -> Result<StatusCode, AppError> {
    import::save(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CapitalInput>,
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
    AppJson(input): AppJson<CapitalInput>,
) -> Result<StatusCode, AppError> {
    service::update(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn loans(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Vec<Loan>>, AppError> {
    service::check_can_view(&actor)?;
    Ok(Json(service::loans(&state.db).await?))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<CapitalInput>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}
