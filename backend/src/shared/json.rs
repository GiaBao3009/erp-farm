use axum::extract::FromRequest;

use crate::error::AppError;

/// Đọc body JSON. Dùng thay `axum::Json` để body sai cũng trả lỗi dạng `{ code, message }`.
#[derive(FromRequest)]
#[from_request(via(axum::Json), rejection(AppError))]
pub struct AppJson<T>(pub T);
