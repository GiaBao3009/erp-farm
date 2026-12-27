use std::{env, net::SocketAddr};

type BoxError = Box<dyn std::error::Error>;

pub struct Config {
    pub database_url: String,
    pub address: SocketAddr,
    pub cookie_secure: bool,
    /// Số điện thoại và mật khẩu của quản trị đầu tiên, chỉ dùng khi chưa có người dùng nào
    pub first_admin: Option<(String, String)>,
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
        })
    }
}
