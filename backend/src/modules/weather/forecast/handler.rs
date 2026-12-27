use axum::{Json, extract::State};

use super::model::Forecast;
use crate::{error::AppError, state::AppState};

/// `null` khi chưa cấu hình tọa độ vườn.
pub async fn get(State(state): State<AppState>) -> Result<Json<Option<Forecast>>, AppError> {
    Ok(Json(state.weather.forecast().await?))
}
