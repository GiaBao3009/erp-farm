use std::{sync::Arc, time::Duration};

use farm_erp_api::{
    app, auth,
    config::Config,
    modules::{
        ai::assistant::client::GeminiClient, farm::guides::advice,
        weather::forecast::client::WeatherClient,
    },
    push::client::PushClient,
    state::AppState,
};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Bước 1: Đọc .env (nếu có) và bật log
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=debug".into()),
        )
        .init();
    let config = Config::from_env()?;

    // Bước 2: Nối database và chạy migration còn thiếu
    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!().run(&db).await?;

    // Bước 3: Tạo quản trị đầu tiên nếu chưa có người dùng nào
    if let Some((phone, password)) = config.first_admin
        && auth::service::create_first_admin(&db, &phone, password).await?
    {
        tracing::info!("Đã tạo tài khoản quản trị {phone}");
    }

    // Bước 4: Mở cổng nhận request
    let listener = TcpListener::bind(config.address).await?;
    tracing::info!("BE chạy tại http://{}", config.address);
    let weather = WeatherClient::new(config.farm_location, config.weather_contact.as_deref())?;
    let push = PushClient::new(config.weather_contact.as_deref())?;
    let state = AppState {
        db,
        cookie_secure: config.cookie_secure,
        farm_location: config.farm_location,
        arcgis_api_key: config.arcgis_api_key.map(Into::into),
        weather: Arc::new(weather),
        ai: Arc::new(GeminiClient::new(config.gemini_api_key)?),
        push: Arc::new(push),
    };
    // Mỗi sáng thứ Hai AI tự gợi ý việc trong tuần
    tokio::spawn(advice::schedule::run(state.clone()));
    axum::serve(listener, app(state)).await?;

    Ok(())
}
