mod common;

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::DefaultBodyLimit,
    http::{Method, StatusCode},
    routing::post,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use farm_erp_api::modules::ai::assistant::client::GeminiClient;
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
    let body = Some(json!({ "disease": "Thán thư" }));
    let disease_uri = format!("{uri}/disease");
    let verified = app
        .send(Method::PUT, &disease_uri, Some(&viewer), body)
        .await;
    assert_eq!(verified.status, StatusCode::FORBIDDEN);
    let photo_uri = format!("{uri}/photo");
    for uri in [URL, &photo_uri] {
        assert_eq!(app.get(uri, &stranger).await.status, StatusCode::FORBIDDEN);
    }
}

/// Máy chủ giả thay Google: luôn nghi Thán thư, ghi lại các câu hỏi.
async fn fake_google() -> (GeminiClient, Arc<Mutex<Vec<Value>>>) {
    let asked: Arc<Mutex<Vec<Value>>> = Arc::default();
    let log = asked.clone();
    let generate = post(async move |Json(body): Json<Value>| {
        log.lock().unwrap().push(body);
        let guesses = json!({ "guesses": [
            { "disease": "Thán thư", "check": "Đốm nâu có vòng." },
            { "disease": "Đốm rong", "check": "Phun abamectin." },
        ] });
        Json(
            json!({ "candidates": [{ "content": { "parts": [{ "text": guesses.to_string() }] } }] }),
        )
    });
    let router = Router::new()
        .route("/v1beta/models/{call}", generate)
        .layer(DefaultBodyLimit::disable());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async { axum::serve(listener, router).await });
    let client = GeminiClient::with_url(Some("khoa-gia".into()), &url).unwrap();
    (client, asked)
}

#[sqlx::test]
async fn ai_guesses_and_a_person_writes_the_real_disease(db: PgPool) {
    let (ai, asked) = fake_google().await;
    let app = TestApp::with_ai(db, ai);
    let admin = app.admin().await.on("pests.diagnoses");
    let mut uris = Vec::new();
    for request in [1, 2] {
        let body = photo(request, &Value::Null);
        let saved = app.send(Method::POST, URL, Some(&admin), Some(body)).await;
        uris.push(format!("{URL}/{}", saved.body.as_str().unwrap()));
    }
    let ask = async |uri: &str| {
        let uri = format!("{uri}/guesses");
        app.send(Method::POST, &uri, Some(&admin), None).await
    };
    let verify = async |uri: &str, disease: Value| {
        let uri = format!("{uri}/disease");
        let body = Some(json!({ "disease": disease }));
        app.send(Method::PUT, &uri, Some(&admin), body).await.status
    };

    // Hỏi hai lần chỉ tốn một lần gọi. Câu nhắc tên hoạt chất bị bỏ, ghi chú không gửi đi
    for _ in 0..2 {
        assert_eq!(ask(&uris[0]).await.status, StatusCode::NO_CONTENT);
    }
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert!(!asked.lock().unwrap()[0].to_string().contains("Lá vàng"));
    let item = app.get(URL, &admin).await.body["items"][1].clone();
    assert_eq!(
        item["guesses"],
        json!([
            { "disease": "Thán thư", "check": "Đốm nâu có vòng." },
            { "disease": "Đốm rong", "check": "" },
        ])
    );
    assert_eq!(item["isRight"], Value::Null);

    // Chưa rõ thì vẫn chờ kiểm tra, ghi bệnh thật rồi thì tính AI sai
    assert_eq!(verify(&uris[0], Value::Null).await, StatusCode::NO_CONTENT);
    let waiting = app.get(&format!("{URL}?state=waiting"), &admin).await.body;
    assert_eq!(waiting["items"].as_array().unwrap().len(), 2);
    assert_eq!(waiting["items"][1]["isUnsure"], true);
    assert_eq!(
        verify(&uris[0], json!("  ")).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        verify(&uris[0], json!(" Cháy  lá ")).await,
        StatusCode::NO_CONTENT
    );
    let known = app.get(&format!("{URL}?state=known"), &admin).await.body;
    assert_eq!(known["items"][0]["disease"], "Cháy lá");
    assert_eq!(known["items"][0]["isRight"], false);

    // Lần hỏi sau gửi kèm ảnh đã rõ bệnh. Trùng tên không kể hoa thường là AI đúng
    ask(&uris[1]).await;
    let question = asked.lock().unwrap()[1].clone();
    let parts = question["contents"][0]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 3);
    assert!(
        parts[0]["text"]
            .as_str()
            .unwrap()
            .contains("Ảnh 2: đã xác nhận là Cháy lá.")
    );
    verify(&uris[1], json!("thán thư")).await;
    let summary = app.get(&format!("{URL}/summary"), &admin).await.body;
    assert_eq!(
        summary,
        json!({ "isEnabled": true, "checkedCount": 2, "rightCount": 1, "waitingCount": 0 })
    );

    // Xóa ảnh thì câu AI đoán xóa theo
    let removed = app.send(Method::DELETE, &uris[1], Some(&admin), None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn a_treatment_that_worked_goes_to_the_library(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("pests.diagnoses");
    let plots = app.get(&format!("{URL}/plots"), &admin).await;
    let plot_id = plots.body[0]["id"].clone();
    let saved = app
        .send(Method::POST, URL, Some(&admin), Some(photo(1, &plot_id)))
        .await;
    let uri = format!("{URL}/{}", saved.body.as_str().unwrap());
    let put = async |path: &str, body: Value| {
        app.send(
            Method::PUT,
            &format!("{uri}/{path}"),
            Some(&admin),
            Some(body),
        )
        .await
        .status
    };
    let successes = async || {
        let body = app.get(&format!("{URL}/successes"), &admin).await.body;
        body.as_array().unwrap().clone()
    };
    let cured = json!({
        "outcome": "cured", "steps": ["Cạo sạch vỏ thối"], "note": " Làm sáng sớm ",
        "group": "FRAC 4 + M03",
    });

    // Chưa rõ bệnh, hoặc cây khỏe, thì chưa ghi kết quả được
    assert_eq!(
        put("outcome", cured.clone()).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    put("disease", json!({ "disease": "Cây khỏe" })).await;
    assert_eq!(
        put("outcome", cured.clone()).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    put("disease", json!({ "disease": "Nứt thân xì mủ" })).await;

    // Thiếu việc đã làm, hoặc ghi tên thuốc thay cho nhóm
    for (key, value) in [
        ("steps", json!([])),
        ("group", json!("Thuốc A")),
        ("group", json!("")),
    ] {
        let mut wrong = cured.clone();
        wrong[key] = value;
        wrong["note"] = json!("");
        assert_eq!(
            put("outcome", wrong).await,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }

    // Khỏi, có đỡ thì vào Thư viện. Không đỡ thì không
    assert_eq!(put("outcome", cured.clone()).await, StatusCode::NO_CONTENT);
    let found = successes().await;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["disease"], "Nứt thân xì mủ");
    assert_eq!(found[0]["treatment"]["note"], "Làm sáng sớm");
    assert_eq!(found[0]["treatment"]["group"], "FRAC 4 + M03");
    let mut failed = cured.clone();
    failed["outcome"] = json!("not_better");
    failed["group"] = json!("none");
    put("outcome", failed).await;
    assert!(successes().await.is_empty());

    // Ghi lại đúng tên bệnh cũ thì giữ kết quả, đổi bệnh khác thì bỏ
    put("outcome", cured).await;
    put("disease", json!({ "disease": "nứt thân xì mủ" })).await;
    assert_eq!(successes().await.len(), 1);
    put("disease", json!({ "disease": "Thối rễ" })).await;
    assert!(successes().await.is_empty());
    let list = app.get(&format!("{URL}?days=30"), &admin).await.body;
    assert_eq!(list["items"][0]["treatment"], Value::Null);
    let actions = app.audit_actions("pest_diagnoses").await;
    assert_eq!(
        actions.iter().filter(|action| *action == "outcome").count(),
        3
    );
}

#[sqlx::test]
async fn medicine_hints_only_show_groups(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on("pests.diagnoses");
    let plots = app.get(&format!("{URL}/plots"), &admin).await;
    let plot_id = plots.body[0]["id"].clone();
    let saved = app
        .send(Method::POST, URL, Some(&admin), Some(photo(1, &plot_id)))
        .await;
    // Thuốc A còn hàng và đã phun ở đồi này, Thuốc B hết hàng
    sqlx::query(
        "WITH s AS (
             INSERT INTO supplies (name, category, unit, quantity, moa_groups)
             VALUES ('Thuốc A', 'pesticide', 'chai', 5, '{FRAC 4,FRAC M03}'),
                    ('Thuốc B', 'pesticide', 'chai', 0, '{FRAC 40}')
             RETURNING id, name
         ), l AS (
             INSERT INTO farm_logs (request_id, kind, plot_id, done_on, note, created_by)
             SELECT gen_random_uuid(), 'spraying', $1::uuid, CURRENT_DATE, '', id
             FROM users LIMIT 1 RETURNING id, created_by
         )
         INSERT INTO stock_movements (request_id, supply_id, kind, quantity, moved_on, farm_log_id, created_by)
         SELECT gen_random_uuid(), s.id, 'issue', 1, CURRENT_DATE, l.id, l.created_by FROM s, l
         WHERE s.name = 'Thuốc A'",
    )
    .bind(plot_id.as_str().unwrap())
    .execute(&app.db)
    .await
    .unwrap();

    let uri = format!("{URL}/{}/medicines", saved.body.as_str().unwrap());
    let hints = app.get(&uri, &admin).await.body;
    let groups = json!(["FRAC 4", "FRAC M03"]);
    assert_eq!(hints, json!({ "inStock": [groups], "lastGroups": groups }));

    // Không được xem Kho, Nhật ký thì không gửi
    let user_id = app.create_user(&admin, "0911111111").await;
    let permissions = json!({ "pests.diagnoses": rights(true, false, false, false) });
    app.create_group(&admin, "Xem bệnh", &[&user_id], permissions)
        .await;
    let viewer = app.caller("0911111111").await.on("pests.diagnoses");
    let hints = app.get(&uri, &viewer).await.body;
    assert_eq!(hints, json!({ "inStock": [], "lastGroups": [] }));
    let body = json!({ "outcome": "cured", "steps": ["Tỉa cành"], "group": "none" });
    let outcome = uri.replace("medicines", "outcome");
    let denied = app
        .send(Method::PUT, &outcome, Some(&viewer), Some(body))
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}
