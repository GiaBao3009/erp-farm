use std::{env, net::SocketAddr};

use crate::modules::weather::forecast::client::Location;

type BoxError = Box<dyn std::error::Error>;

pub struct Config {
    pub database_url: String,
    pub address: SocketAddr,
    pub cookie_secure: bool,
    /// Số điện thoại và mật khẩu của quản trị đầu tiên, chỉ dùng khi chưa có người dùng nào
    pub first_admin: Option<(String, String)>,
    /// Tọa độ vườn để lấy thời tiết và chỉ đường. Trống thì chưa có hai phần này
    pub farm_location: Option<Location>,
    /// Email hoặc trang web gửi kèm cho MET Norway
    pub weather_contact: Option<String>,
    /// Khóa ArcGIS để bản đồ Tổng quan hiện ảnh vệ tinh Esri. Trống thì chỉ có hình vẽ
    pub arcgis_api_key: Option<String>,
    /// Khóa Gemini của chủ vườn. Trống thì chưa bật AI
    pub gemini_api_key: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, BoxError> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| "Thiếu DATABASE_URL, xem backend/.env.example")?;
        // Máy dev chỉ mở cho chính máy đó. Khi deploy đặt HOST=0.0.0.0
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let port = env::var("PORT").unwrap_or_else(|_| "8080".into());

        Ok(Self {
            database_url,
            address: SocketAddr::new(host.parse()?, port.parse()?),
            cookie_secure: env::var("COOKIE_SECURE").map_or(true, |value| value != "false"),
            first_admin: env::var("ADMIN_PHONE")
                .ok()
                .zip(env::var("ADMIN_PASSWORD").ok()),
            farm_location: farm_location()?,
            weather_contact: filled("WEATHER_CONTACT"),
            arcgis_api_key: filled("ARCGIS_API_KEY"),
            gemini_api_key: filled("GEMINI_API_KEY"),
        })
    }
}

/// Biến có trong `.env` nhưng để trống thì coi như chưa khai báo.
fn filled(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn farm_location() -> Result<Option<Location>, BoxError> {
    match (filled("FARM_LATITUDE"), filled("FARM_LONGITUDE")) {
        (Some(latitude), Some(longitude)) => Ok(Some(Location {
            latitude: latitude.trim().parse()?,
            longitude: longitude.trim().parse()?,
        })),
        (None, None) => Ok(None),
        _ => Err("Phải điền cả FARM_LATITUDE và FARM_LONGITUDE".into()),
    }
}
