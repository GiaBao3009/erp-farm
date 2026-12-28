use axum::{Extension, Json, extract::State};

use super::{model::Dashboard, service};
use crate::{auth::model::CurrentUser, error::AppError, state::AppState};

pub async fn get(
    State(state): State<AppState>,
    Extension(actor): Extension<CurrentUser>,
) -> Result<Json<Dashboard>, AppError> {
    Ok(Json(
        service::get(&state.db, &actor, state.farm_location).await?,
    ))
}
