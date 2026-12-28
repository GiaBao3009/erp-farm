use std::time::{Duration, Instant};

use chrono::Utc;
use tokio::sync::Mutex;

use super::{model::Forecast, parse::parse};
use crate::error::AppError;

const URL: &str = "https://api.met.no/weatherapi/locationforecast/2.0/compact";
/// MET Norway yêu cầu không gọi dồn dập, dự báo cũng không đổi nhanh hơn
const CACHE_TIME: Duration = Duration::from_secs(30 * 60);
/// Lỗi thì nghỉ chừng này rồi mới gọi lại
const RETRY_AFTER: Duration = Duration::from_secs(60);
const TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Location {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Default)]
struct Cache {
    /// Dữ liệu gốc: mỗi lần đọc thì tính lại theo giờ hiện tại
    body: Option<(Instant, serde_json::Value)>,
    failed_at: Option<Instant>,
}

/// Lấy dự báo và giữ lại dùng chung cho mọi người.
pub struct WeatherClient {
    http: reqwest::Client,
    location: Option<Location>,
    cache: Mutex<Cache>,
}

impl WeatherClient {
    /// `contact` là email hoặc trang web để MET Norway liên hệ, họ yêu cầu khi dùng thật.
    pub fn new(location: Option<Location>, contact: Option<&str>) -> reqwest::Result<Self> {
        let agent = match contact {
            Some(contact) => format!("farm-erp-api/0.1 {contact}"),
            None => "farm-erp-api/0.1".into(),
        };
        // Đã cài rồi thì dùng luôn. ring chưa có mã hóa hậu lượng tử, đủ cho dữ liệu công khai
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        Ok(Self {
            http: reqwest::Client::builder()
                .user_agent(agent)
                .timeout(TIMEOUT)
                .build()?,
            location,
            cache: Mutex::default(),
        })
    }

    pub async fn forecast(&self) -> Result<Option<Forecast>, AppError> {
        let Some(location) = self.location else {
            return Ok(None);
        };
        let mut cache = self.cache.lock().await;

        // Bước 1: Bản đang giữ đã cũ thì lấy bản mới. Lỗi thì vẫn dùng bản cũ nếu có
        let is_fresh = |at: Instant, time| at.elapsed() < time;
        let has_fresh_body = matches!(&cache.body, Some((at, _)) if is_fresh(*at, CACHE_TIME));
        let just_failed = cache.failed_at.is_some_and(|at| is_fresh(at, RETRY_AFTER));
        if !has_fresh_body && !just_failed {
            match self.download(location).await {
                Ok(body) => {
                    *cache = Cache {
                        body: Some((Instant::now(), body)),
                        failed_at: None,
                    }
                }
                Err(error) => {
                    // Bỏ địa chỉ khỏi log vì có tọa độ vườn
                    tracing::warn!(error = %error.without_url(), "weather error");
                    cache.failed_at = Some(Instant::now());
                }
            }
        }

        // Bước 2: Đọc theo giờ hiện tại. Bản cũ quá không còn giờ này thì báo lỗi
        cache
            .body
            .as_ref()
            .and_then(|(_, body)| parse(body, Utc::now()))
            .map(Some)
            .ok_or(AppError::Unavailable(
                "Chưa lấy được thời tiết, thử lại sau ít phút",
            ))
    }

    async fn download(&self, location: Location) -> reqwest::Result<serde_json::Value> {
        // MET Norway yêu cầu tọa độ tối đa 4 số lẻ
        let url = format!(
            "{URL}?lat={:.4}&lon={:.4}",
            location.latitude, location.longitude
        );
        self.http
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
