use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;

/// Dự báo tại vườn, lấy từ MET Norway.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    /// Lúc MET Norway cập nhật dự báo
    pub updated_at: DateTime<Utc>,
    pub now: CurrentWeather,
    pub days: Vec<DayForecast>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentWeather {
    /// Độ C
    pub temperature: f64,
    /// Phần trăm
    pub humidity: f64,
    /// Km/giờ
    pub wind_speed: f64,
    /// Mã trời của MET Norway, ví dụ `partlycloudy_night`
    pub symbol: String,
    /// Milimét, tổng 24 giờ tới
    pub rain_next24h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayForecast {
    pub date: NaiveDate,
    pub min_temperature: f64,
    pub max_temperature: f64,
    /// Milimét, tổng cả ngày
    pub rain: f64,
}
