mod common;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{TestApp, rights};

const FORECAST: &str = "/api/weather/forecast";

#[sqlx::test]
async fn no_location_means_no_weather(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    for screen in ["weather.forecast", "overview.dashboard"] {
        let response = app.get(FORECAST, &admin.on(screen)).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        assert_eq!(response.body, Value::Null);
    }
}

#[sqlx::test]
async fn needs_the_right_to_view(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = app.create_user(&admin, "0911111111").await;
    let plots = json!({ "farm.plots": rights(true, false, false, false) });
    app.create_group(&admin, "Vườn", &[&id], plots).await;
    let staff = app.caller("0911111111").await;
    for screen in ["weather.forecast", "farm.plots"] {
        let response = app.get(FORECAST, &staff.on(screen)).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}
