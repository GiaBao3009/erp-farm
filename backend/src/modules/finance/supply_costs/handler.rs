use axum::{
    Json,
    extract::{Query, State},
};

use crate::{
    error::AppError,
    modules::warehouse::stock::{self, model::SupplyReport},
    shared::period::Period,
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    Query(period): Query<Period>,
) -> Result<Json<SupplyReport>, AppError> {
    Ok(Json(
        stock::service::supply_report(&state.db, period).await?,
    ))
}
