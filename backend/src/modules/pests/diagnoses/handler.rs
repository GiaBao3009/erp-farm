use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    model::{
        Diagnosis, DiagnosisFilter, DiagnosisInput, DiseaseInput, MedicineHints, PestSummary,
        PlotOption, Success, Treatment,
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

pub async fn list(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
    Query(filter): Query<DiagnosisFilter>,
) -> Result<Json<Page<Diagnosis>>, AppError> {
    Ok(Json(service::list(&state.db, &filter, &page).await?))
}

pub async fn plots(State(state): State<AppState>) -> Result<Json<Vec<PlotOption>>, AppError> {
    Ok(Json(service::plots(&state.db).await?))
}

pub async fn photo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    Ok(jpeg_response(service::photo(&state.db, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<DiagnosisInput>,
) -> Result<(StatusCode, Json<Option<Uuid>>), AppError> {
    let id = service::create(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(id)))
}

pub async fn summary(State(state): State<AppState>) -> Result<Json<PestSummary>, AppError> {
    Ok(Json(service::summary(&state.db, &state.ai).await?))
}

pub async fn ask(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::ask(&state.db, &state.ai, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn verify(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<DiseaseInput>,
) -> Result<StatusCode, AppError> {
    service::verify(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn save_outcome(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<Treatment>,
) -> Result<StatusCode, AppError> {
    service::save_outcome(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn successes(State(state): State<AppState>) -> Result<Json<Vec<Success>>, AppError> {
    Ok(Json(service::successes(&state.db).await?))
}

pub async fn medicines(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<Json<MedicineHints>, AppError> {
    Ok(Json(service::medicines(&state.db, &actor, id).await?))
}

pub async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
