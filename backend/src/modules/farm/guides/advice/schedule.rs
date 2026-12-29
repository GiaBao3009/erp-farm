use std::time::Duration;

use chrono::Utc;

use super::service;
use crate::state::AppState;

/// Máy chủ tắt đúng sáng thứ Hai thì bật lại trong ngày vẫn kịp soạn. Lỗi thì lần sau thử lại.
const CHECK_EVERY: Duration = Duration::from_secs(30 * 60);

/// Chạy nền suốt đời máy chủ: mỗi sáng thứ Hai soạn gợi ý cho cả vườn.
pub async fn run(state: AppState) {
    // Chưa có khóa thì không có gì để làm. Điền khóa xong phải chạy lại máy chủ
    if !state.ai.is_enabled() {
        return;
    }
    let mut timer = tokio::time::interval(CHECK_EVERY);
    loop {
        timer.tick().await;
        match service::run_weekly(&state.db, &state.ai, &state.weather, Utc::now()).await {
            Ok(true) => tracing::info!("Đã soạn gợi ý tuần này cho Cẩm nang"),
            Ok(false) => {}
            Err(error) => tracing::warn!(%error, "weekly advice error"),
        }
    }
}
