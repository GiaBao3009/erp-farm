use std::sync::Arc;

use crate::{
    modules::{
        ai::assistant::client::GeminiClient,
        weather::forecast::client::{Location, WeatherClient},
    },
    push::client::PushClient,
};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    /// Cookie đăng nhập chỉ gửi qua HTTPS. Chỉ tắt trên máy dev.
    pub cookie_secure: bool,
    /// Tọa độ vườn, trống là chưa khai báo
    pub farm_location: Option<Location>,
    /// Khóa ảnh vệ tinh, gửi cho trình duyệt của người xem Tổng quan
    pub arcgis_api_key: Option<Arc<str>>,
    pub weather: Arc<WeatherClient>,
    pub ai: Arc<GeminiClient>,
    /// Gửi tin về điện thoại
    pub push: Arc<PushClient>,
}
