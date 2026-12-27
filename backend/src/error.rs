use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Bạn cần đăng nhập")]
    Unauthorized,
    #[error("Sai số điện thoại hoặc mật khẩu, hoặc tài khoản đang bị khóa")]
    LoginFailed,
    #[error("Bạn cần đổi mật khẩu trước khi dùng tiếp")]
    PasswordChangeRequired,
    #[error("{0}")]
    Forbidden(&'static str),
    #[error("Không tìm thấy dữ liệu")]
    NotFound,
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Conflict(String),
    /// Dịch vụ bên ngoài (thời tiết) đang không gọi được
    #[error("{0}")]
    Unavailable(&'static str),
    #[error("Dữ liệu gửi lên không đúng định dạng")]
    InvalidJson(#[from] JsonRejection),
    #[error("Lỗi hệ thống")]
    Database(#[from] sqlx::Error),
    #[error("Lỗi hệ thống")]
    Internal(String),
}

impl AppError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    /// Trùng dữ liệu UNIQUE thì báo `message`, lỗi khác giữ nguyên.
    pub fn on_unique(error: sqlx::Error, message: &str) -> Self {
        match error.as_database_error() {
            Some(source) if source.is_unique_violation() => Self::Conflict(message.into()),
            _ => Self::Database(error),
        }
    }

    /// Vướng khóa ngoại (dữ liệu nối không tồn tại, hoặc còn nơi khác đang dùng) thì trả `mapped`.
    pub fn on_foreign_key(error: sqlx::Error, mapped: Self) -> Self {
        match error.as_database_error() {
            Some(source) if source.is_foreign_key_violation() => mapped,
            _ => Self::Database(error),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "UNAUTHORIZED"),
            Self::LoginFailed => (StatusCode::UNAUTHORIZED, "LOGIN_FAILED"),
            Self::PasswordChangeRequired => (StatusCode::FORBIDDEN, "PASSWORD_CHANGE_REQUIRED"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "FORBIDDEN"),
            Self::NotFound => (StatusCode::NOT_FOUND, "NOT_FOUND"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "VALIDATION"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "CONFLICT"),
            Self::Unavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "UNAVAILABLE"),
            Self::InvalidJson(source) => (source.status(), "INVALID_JSON"),
            // Chi tiết lỗi hệ thống chỉ ghi log, không trả ra ngoài
            Self::Database(source) => {
                tracing::error!(error = ?source, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL")
            }
            Self::Internal(source) => {
                tracing::error!(error = source, "internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL")
            }
        };
        let body = serde_json::json!({ "code": code, "message": self.to_string() });
        (status, Json(body)).into_response()
    }
}
