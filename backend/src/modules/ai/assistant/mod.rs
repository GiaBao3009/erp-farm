pub mod client;
mod handler;
pub mod model;
mod prompt;
mod read;
pub mod service;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};

use crate::{
    auth::{
        guard::guard,
        screen::{AI_ASSISTANT, Action::View, Screen, WAREHOUSE_STOCK},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[AI_ASSISTANT];
/// Chụp nhãn thuốc nằm trong form vật tư của Kho.
const LABEL_SCREENS: &[Screen] = &[WAREHOUSE_STOCK];
/// Đủ cho một ảnh 1,5 MB và một phút ghi âm, dạng base64
const MAX_BODY: usize = 6_000_000;

/// Nói AI: nghe nói, đọc ảnh rồi soạn bản nháp. Không tự lưu gì, người dùng bấm Lưu mới ghi.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/ai/assistant/options",
            guard(get(handler::options), View, SCREENS),
        )
        .route(
            "/api/ai/assistant/drafts",
            guard(post(handler::draft), View, SCREENS),
        )
        // Lưu một hóa đơn: phân thuốc vào Kho, còn lại vào Chi phí. Quyền từng phần kiểm tra ở service
        .route(
            "/api/ai/assistant/bills",
            guard(post(handler::save_bill), View, SCREENS),
        )
        .route(
            "/api/ai/assistant/labels",
            guard(post(handler::read_label), View, LABEL_SCREENS),
        )
        .layer(DefaultBodyLimit::max(MAX_BODY))
}
