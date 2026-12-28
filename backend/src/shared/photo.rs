use axum::{http::header, response::IntoResponse};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

use crate::error::AppError;

/// Trùng với ràng buộc của các bảng. Máy người dùng đã thu nhỏ ảnh nên thường chỉ vài trăm KB
pub const MAX_PHOTO_BYTES: usize = 1_500_000;
pub const MAX_THUMBNAIL_BYTES: usize = 60_000;
const JPEG_START: &[u8] = &[0xFF, 0xD8, 0xFF];

/// Ảnh người dùng gửi lên, JPEG dạng base64.
#[derive(Debug, Deserialize)]
pub struct PhotoInput {
    pub photo: String,
    pub thumbnail: String,
}

pub struct Photo {
    pub photo: Vec<u8>,
    pub thumbnail: Vec<u8>,
}

impl PhotoInput {
    pub fn read(&self) -> Result<Photo, AppError> {
        Ok(Photo {
            photo: read_jpeg(&self.photo, MAX_PHOTO_BYTES)?,
            thumbnail: read_jpeg(&self.thumbnail, MAX_THUMBNAIL_BYTES)?,
        })
    }
}

pub fn read_jpeg(text: &str, max_bytes: usize) -> Result<Vec<u8>, AppError> {
    let bytes = STANDARD
        .decode(text)
        .ok()
        .filter(|bytes| bytes.starts_with(JPEG_START))
        .ok_or_else(|| AppError::validation("Không đọc được ảnh, hãy chọn ảnh khác"))?;
    if bytes.len() > max_bytes {
        return Err(AppError::validation("Ảnh quá lớn, hãy chọn ảnh khác"));
    }
    Ok(bytes)
}

/// Trả ảnh ra API. Ảnh trong vườn là riêng tư nên không cho nơi khác giữ lại.
pub fn jpeg_response(photo: Vec<u8>) -> impl IntoResponse {
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::CACHE_CONTROL, "private, no-store"),
    ];
    (headers, photo)
}
