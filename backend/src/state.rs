use std::sync::Arc;

use crate::modules::weather::forecast::client::WeatherClient;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    /// Cookie đăng nhập chỉ gửi qua HTTPS. Chỉ tắt trên máy dev.
    pub cookie_secure: bool,
    pub weather: Arc<WeatherClient>,
}
