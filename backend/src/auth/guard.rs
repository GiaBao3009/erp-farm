use axum::{
    extract::{Request, State},
    http::{HeaderMap, header},
    middleware::{Next, from_fn_with_state},
    response::Response,
    routing::MethodRouter,
};

use super::{
    model::CurrentUser,
    screen::{Action, Screen},
    service,
};
use crate::{error::AppError, state::AppState};

pub const SCREEN_HEADER: &str = "x-screen-code";
pub const SESSION_COOKIE: &str = "session";

#[derive(Clone, Copy)]
struct Rule {
    action: Action,
    screens: &'static [Screen],
}

/// Gắn quyền cho một API: người gọi phải có `action` trên màn hình ghi trong `x-screen-code`,
/// và màn hình đó phải nằm trong `screens`.
///
/// `screens` là danh sách màn hình được dùng API này. Không được bỏ bước so danh sách:
/// header do client gửi nên có thể bị sửa thành màn hình khác.
pub fn guard(
    route: MethodRouter<AppState>,
    action: Action,
    screens: &'static [Screen],
) -> MethodRouter<AppState> {
    route.route_layer(from_fn_with_state(
        Rule { action, screens },
        check_permission,
    ))
}

async fn check_permission(
    State(rule): State<Rule>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = request
        .extensions()
        .get::<CurrentUser>()
        .ok_or(AppError::Unauthorized)?;
    if user.must_change_password {
        return Err(AppError::PasswordChangeRequired);
    }

    let code = request
        .headers()
        .get(SCREEN_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let screen = rule
        .screens
        .iter()
        .find(|screen| screen.code == code)
        .ok_or(AppError::Forbidden(
            "Màn hình này không dùng được chức năng này",
        ))?;
    if !user.permissions.allows(screen.code, rule.action) {
        return Err(AppError::Forbidden("Bạn không có quyền làm việc này"));
    }

    Ok(next.run(request).await)
}

/// Chặn người chưa đăng nhập. Người đã đăng nhập thì gắn `CurrentUser` vào request.
pub async fn authenticate(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = session_token(request.headers()).ok_or(AppError::Unauthorized)?;
    let user = service::find_current_user(&state.db, token)
        .await?
        .ok_or(AppError::Unauthorized)?;

    request.extensions_mut().insert(user);
    Ok(next.run(request).await)
}

pub fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}
