use axum::{
    Json,
    extract::{Query, State},
};

use crate::{
    error::AppError,
    modules::labor::work_orders::{self, model::LaborReport},
    shared::period::Period,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Result<Json<LaborReport>, AppError> {
    let period = period.validate()?;
    Ok(Json(
        work_orders::service::labor_report(&state.db, period).await?,
    ))
}
