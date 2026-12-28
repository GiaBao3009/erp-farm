mod common;

use axum::http::{Method, StatusCode};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{TestApp, rights, test_id};

const URL: &str = "/api/pests/diagnoses";

fn jpeg(size: usize) -> String {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
    bytes.resize(size, 0);
    STANDARD.encode(bytes)
}

fn photo(request: u8, plot_id: &Value) -> Value {
    json!({
        "requestId": test_id(request), "plotId": plot_id, "note": " Lá vàng ",
        "photo": jpeg(1_000_000), "thumbnail": jpeg(5_000),
    })
}

#[sqlx::test]
async fn a_photo_is_saved_once_listed_and_deleted(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("pests.diagnoses");
    let plots = app.get(&format!("{URL}/plots"), &admin).await;
    let plot_id = plots.body[0]["id"].clone();

    // Gửi hai lần do mất sóng thì chỉ lưu một ảnh. Không ghi lô cũng được
    for body in [
        photo(1, &plot_id),
        photo(1, &plot_id),
        photo(2, &Value::Null),
    ] {
        let saved = app.send(Method::POST, URL, Some(&admin), Some(body)).await;
        assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    }
    let list = app.get(&format!("{URL}?days=30"), &admin).await.body;
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
    assert_eq!(list["items"][0]["hillName"], Value::Null);
    assert_eq!(list["items"][1]["note"], "Lá vàng");
    assert_eq!(list["items"][1]["thumbnail"], jpeg(5_000));

    // Ảnh lớn đọc riêng, xóa rồi thì không còn
    let uri = format!("{URL}/{}", list["items"][1]["id"].as_str().unwrap());
    let photo_uri = format!("{uri}/photo");
    assert_eq!(app.get(&photo_uri, &admin).await.status, StatusCode::OK);
    let removed = app.send(Method::DELETE, &uri, Some(&admin), None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let missing = app.get(&photo_uri, &admin).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn old_photos_are_left_out_of_a_short_period(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("pests.diagnoses");
    app.send(
        Method::POST,
        URL,
        Some(&admin),
        Some(photo(1, &Value::Null)),
    )
    .await;
    sqlx::query("UPDATE pest_diagnoses SET created_at = now() - interval '40 days'")
        .execute(&app.db)
        .await
        .unwrap();

    for (query, count) in [("?days=30", 0), ("?days=90", 1), ("", 1)] {
        let list = app.get(&format!("{URL}{query}"), &admin).await.body;
        assert_eq!(list["items"].as_array().unwrap().len(), count, "{query}");
    }
}

#[sqlx::test]
async fn only_small_jpeg_photos_are_accepted(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("pests.diagnoses");
    let png = STANDARD.encode([0x89, 0x50, 0x4E, 0x47]);

    for (field, value) in [
        ("photo", json!("không phải base64")),
        ("photo", json!(png)),
        ("photo", json!(jpeg(1_500_001))),
        ("thumbnail", json!(jpeg(60_001))),
        ("plotId", json!(test_id(9))),
        ("note", json!("a".repeat(501))),
    ] {
        let mut body = photo(1, &Value::Null);
        body[field] = value;
        let response = app.send(Method::POST, URL, Some(&admin), Some(body)).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
    }
}

#[sqlx::test]
async fn rights_are_checked(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let viewer = app.create_user(&admin, "0900000002").await;
    app.create_group(
        &admin,
        "Chỉ xem",
        &[&viewer],
        json!({ "pests.diagnoses": rights(true, false, false, false) }),
    )
    .await;
    app.create_user(&admin, "0900000003").await;
    let viewer = app.caller("0900000002").await.on("pests.diagnoses");
    let stranger = app.caller("0900000003").await.on("pests.diagnoses");

    assert_eq!(app.get(URL, &viewer).await.status, StatusCode::OK);
    let created = app
        .send(
            Method::POST,
            URL,
            Some(&viewer),
            Some(photo(1, &Value::Null)),
        )
        .await;
    assert_eq!(created.status, StatusCode::FORBIDDEN);
    let uri = format!("{URL}/{}", test_id(1));
    let removed = app.send(Method::DELETE, &uri, Some(&viewer), None).await;
    assert_eq!(removed.status, StatusCode::FORBIDDEN);
    let photo_uri = format!("{uri}/photo");
    for uri in [URL, &photo_uri] {
        assert_eq!(app.get(uri, &stranger).await.status, StatusCode::FORBIDDEN);
    }
}
