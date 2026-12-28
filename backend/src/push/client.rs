use std::time::Duration;

use chrono::Utc;
use reqwest::{Url, redirect::Policy};

use super::{
    crypto::{SigningKey, encrypt},
    model::Subscription,
};
use crate::error::AppError;

const TIMEOUT: Duration = Duration::from_secs(10);
/// Điện thoại tắt máy thì hãng giữ tin tối đa một ngày
const KEEP_SECONDS: u32 = 86_400;
const SIGNATURE_SECONDS: i64 = 12 * 3_600;
/// Hãng bắt buộc có địa chỉ liên hệ. Dùng khi chưa điền WEATHER_CONTACT
const DEFAULT_CONTACT: &str = "mailto:admin@example.com";

/// Nơi nhận tin của Chrome, Firefox, Edge và Safari. Địa chỉ do điện thoại gửi lên,
/// không chặn thì có thể bị lợi dụng để máy chủ gọi vào mạng nội bộ.
const HOSTS: &[&str] = &["fcm.googleapis.com"];
const HOST_SUFFIXES: &[&str] = &[
    ".push.services.mozilla.com",
    ".notify.windows.com",
    ".push.apple.com",
];

#[derive(Debug, PartialEq, Eq)]
pub enum Delivery {
    Sent,
    /// Điện thoại đã gỡ app hoặc tắt báo tin
    Gone,
}

pub struct PushClient {
    http: reqwest::Client,
    contact: String,
    /// Địa chỉ gốc được phép thêm, chỉ dùng khi test
    test_origin: Option<String>,
}

impl PushClient {
    pub fn new(contact: Option<&str>) -> reqwest::Result<Self> {
        // Đã cài rồi thì dùng luôn, như phần thời tiết
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let contact = match contact.map(str::trim) {
            Some(link) if link.starts_with("https://") => link.into(),
            Some(email) if email.contains('@') => format!("mailto:{email}"),
            _ => DEFAULT_CONTACT.into(),
        };
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(TIMEOUT)
                .redirect(Policy::none())
                .build()?,
            contact,
            test_origin: None,
        })
    }

    pub fn with_test_origin(origin: &str) -> reqwest::Result<Self> {
        Ok(Self {
            test_origin: Some(origin.into()),
            ..Self::new(None)?
        })
    }

    pub fn accepts(&self, endpoint: &str) -> bool {
        let Ok(url) = Url::parse(endpoint) else {
            return false;
        };
        if self.test_origin.as_deref() == Some(&url.origin().ascii_serialization()) {
            return true;
        }
        let host = url.host_str().unwrap_or_default();
        url.scheme() == "https"
            && url.port().is_none()
            && (HOSTS.contains(&host) || HOST_SUFFIXES.iter().any(|suffix| host.ends_with(suffix)))
    }

    pub async fn send(
        &self,
        key: &SigningKey,
        to: &Subscription,
        message: &[u8],
    ) -> Result<Delivery, AppError> {
        // Bước 1: Mã hóa và ký
        let internal = |reason: &str| AppError::Internal(format!("push: {reason}"));
        if !self.accepts(&to.endpoint) {
            return Err(internal("endpoint not allowed"));
        }
        let url = Url::parse(&to.endpoint).map_err(|_| internal("bad endpoint"))?;
        let body = encrypt(message, &to.public_key, &to.auth).map_err(|_| internal("encrypt"))?;
        let authorization = key
            .authorization(
                &url.origin().ascii_serialization(),
                &self.contact,
                Utc::now().timestamp() + SIGNATURE_SECONDS,
            )
            .map_err(|_| internal("sign"))?;

        // Bước 2: Gửi. Địa chỉ là bí mật của điện thoại nên không ghi vào log
        let response = self
            .http
            .post(url)
            .header("authorization", authorization)
            .header("content-encoding", "aes128gcm")
            .header("ttl", KEEP_SECONDS)
            .header("urgency", "high")
            .body(body)
            .send()
            .await
            .map_err(|error| internal(&error.without_url().to_string()))?;
        match response.status().as_u16() {
            200..=299 => Ok(Delivery::Sent),
            404 | 410 => Ok(Delivery::Gone),
            status => Err(internal(&format!("status {status}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_browser_vendors_are_called() {
        let client = PushClient::new(None).unwrap();
        for endpoint in [
            "https://fcm.googleapis.com/fcm/send/a",
            "https://updates.push.services.mozilla.com/wpush/v2/a",
            "https://web.push.apple.com/a",
        ] {
            assert!(client.accepts(endpoint), "{endpoint}");
        }
        for endpoint in [
            "http://fcm.googleapis.com/a",
            "https://fcm.googleapis.com:8443/a",
            "https://fcm.googleapis.com.example.com/a",
            "https://fcm.googleapis.com@127.0.0.1/a",
            "https://evilpush.apple.com/a",
            "http://127.0.0.1:5433/",
            "không phải link",
        ] {
            assert!(!client.accepts(endpoint), "{endpoint}");
        }
    }
}
