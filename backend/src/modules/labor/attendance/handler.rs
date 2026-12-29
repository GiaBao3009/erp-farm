use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use uuid::Uuid;

use super::{
    model::{
        AssignmentDetail, Attendance, AttendanceOptions, CheckInInput, CheckOutInput, CreateInput,
        DayItem, DayQuery, DoneInput, PhotoQuery, TimeInput, Worker, WorkerInput,
    },
    service,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::labor::work_orders::model::{FinishQuestion, TaskInput},
    shared::{json::AppJson, photo::jpeg_response},
    state::AppState,
};

pub async fn day(
    State(state): State<AppState>,
    Query(query): Query<DayQuery>,
) -> Result<Json<Vec<DayItem>>, AppError> {
    Ok(Json(service::day(&state.db, query.date).await?))
}

pub async fn options(State(state): State<AppState>) -> Result<Json<AttendanceOptions>, AppError> {
    Ok(Json(service::options(&state.db).await?))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<AssignmentDetail>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}

pub async fn photo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(query): Query<PhotoQuery>,
) -> Result<impl IntoResponse, AppError> {
    let photo = service::photo(&state.db, id, query.is_small).await?;
    Ok(jpeg_response(photo))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CreateInput>,
) -> Result<StatusCode, AppError> {
    service::create(&state.db, &actor, input).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<TaskInput>,
) -> Result<StatusCode, AppError> {
    service::update(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn undo_start(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::undo_start(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn finish_question(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<FinishQuestion>, AppError> {
    Ok(Json(service::finish_question(&state.db, id).await?))
}

pub async fn set_done(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<DoneInput>,
) -> Result<StatusCode, AppError> {
    service::set_done(&state.db, &actor, id, input).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn check_in(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CheckInInput>,
) -> Result<(StatusCode, Json<Attendance>), AppError> {
    let entry = service::check_in(&state.db, &actor, input).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

pub async fn check_out(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    AppJson(input): AppJson<CheckOutInput>,
) -> Result<Json<Vec<Attendance>>, AppError> {
    Ok(Json(service::check_out(&state.db, &actor, input).await?))
}

pub async fn update_entry(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<TimeInput>,
) -> Result<Json<Attendance>, AppError> {
    let entry = service::update_entry(&state.db, &actor, id, input).await?;
    Ok(Json(entry))
}

pub async fn remove_entry(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service::remove_entry(&state.db, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_workers(State(state): State<AppState>) -> Result<Json<Vec<Worker>>, AppError> {
    Ok(Json(service::list_workers(&state.db).await?))
}

pub async fn update_worker(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
    Path(id): Path<Uuid>,
    AppJson(input): AppJson<WorkerInput>,
) -> Result<Json<Worker>, AppError> {
    let worker = service::update_worker(&state.db, &actor, id, input).await?;
    Ok(Json(worker))
}
