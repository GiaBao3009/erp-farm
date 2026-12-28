use axum::{
    Json,
    extract::{Query, State},
};

use crate::{
    error::AppError,
    modules::labor::work_orders::{self, model::WorkerReport},
    shared::period::Period,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Result<Json<Vec<WorkerReport>>, AppError> {
    let period = period.validate()?;
    Ok(Json(
        work_orders::service::worker_reports(&state.db, period).await?,
    ))
}
