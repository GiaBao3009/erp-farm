use axum::{
    Extension, Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{AppendHeaders, IntoResponse},
};

use super::{
    guard::{SESSION_COOKIE, session_token},
    model::{ChangePasswordInput, CurrentUser, LoginInput, Me},
    service::{self, SESSION_DAYS},
};
use crate::{error::AppError, shared::json::AppJson, state::AppState};

pub async fn login(
    State(state): State<AppState>,
    AppJson(input): AppJson<LoginInput>,
) -> Result<impl IntoResponse, AppError> {
    let token = service::login(&state.db, input).await?;
    let user = service::find_current_user(&state.db, &token)
        .await?
        .ok_or(AppError::Unauthorized)?;
    let cookie = session_cookie(&state, &token, i64::from(SESSION_DAYS) * 86_400);
    Ok((
        AppendHeaders([(header::SET_COOKIE, cookie)]),
        Json(Me::from(user)),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    if let Some(token) = session_token(&headers) {
        service::logout(&state.db, token).await?;
    }
    let cookie = session_cookie(&state, "", 0);
    Ok((
        AppendHeaders([(header::SET_COOKIE, cookie)]),
        StatusCode::NO_CONTENT,
    ))
}

pub async fn me(Extension(user): Extension<CurrentUser>) -> Json<Me> {
    Json(user.into())
}

pub async fn change_password(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    AppJson(input): AppJson<ChangePasswordInput>,
) -> Result<impl IntoResponse, AppError> {
    let token = service::change_password(&state.db, &user, input).await?;
    let cookie = session_cookie(&state, &token, i64::from(SESSION_DAYS) * 86_400);
    Ok((
        AppendHeaders([(header::SET_COOKIE, cookie)]),
        StatusCode::NO_CONTENT,
    ))
}

// HttpOnly: JavaScript không đọc được. SameSite=Lax: trang khác không gửi hộ request ghi dữ liệu.
fn session_cookie(state: &AppState, token: &str, max_age: i64) -> String {
    let secure = if state.cookie_secure { "; Secure" } else { "" };
    format!(
        "{SESSION_COOKIE}={token}; Path=/api; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    )
}
