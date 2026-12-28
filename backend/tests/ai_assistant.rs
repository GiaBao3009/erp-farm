//! Nói AI. Test dựng một máy chủ giả thay cho Google, không gọi ra ngoài.
mod common;

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, Method, StatusCode},
    routing::{get, post},
};
use farm_erp_api::modules::ai::assistant::client::GeminiClient;
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const JPEG: &str = "/9j/";

/// Máy chủ giả: trả lời đúng `answer`, ghi lại câu hỏi cuối cùng.
#[derive(Clone)]
struct FakeGoogle {
    answer: Arc<Value>,
    asked: Arc<Mutex<Option<(String, Value)>>>,
}

async fn generate(
    State(google): State<FakeGoogle>,
    Path(call): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> (StatusCode, Json<Value>) {
    if headers["x-goog-api-key"] != "khoa-gia" {
        return (StatusCode::FORBIDDEN, Json(Value::Null));
    }
    *google.asked.lock().unwrap() = Some((call, body));
    let text = google.answer.to_string();
    let parts = json!([{ "text": "nghĩ", "thought": true }, { "text": text }]);
    let answer = json!({ "candidates": [{ "content": { "parts": parts } }] });
    (StatusCode::OK, Json(answer))
}

async fn models() -> Json<Value> {
    Json(json!({ "models": [
        { "name": "models/gemini-b", "supportedGenerationMethods": ["generateContent"] },
        { "name": "models/gemini-a", "supportedGenerationMethods": ["generateContent"] },
        { "name": "models/gemini-embed", "supportedGenerationMethods": ["embedContent"] },
        { "name": "models/veo", "supportedGenerationMethods": ["generateContent"] },
    ] }))
}

struct Assistant {
    app: TestApp,
    admin: Caller,
    google: FakeGoogle,
}

impl Assistant {
    async fn new(db: PgPool, key: &str, answer: Value) -> Self {
        let google = FakeGoogle {
            answer: Arc::new(answer),
            asked: Arc::default(),
        };
        let router = Router::new()
            .route("/v1beta/models", get(models))
            .route("/v1beta/models/{call}", post(generate))
            .with_state(google.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async { axum::serve(listener, router).await });
        let app = TestApp::with_ai(db, GeminiClient::with_url(Some(key.into()), &url).unwrap());
        let admin = app.admin().await.on("ai.assistant");
        Self { app, admin, google }
    }

    async fn post(&self, screen: &'static str, uri: &str, body: Value) -> TestResponse {
        let caller = self.admin.on(screen);
        self.app
            .send(Method::POST, uri, Some(&caller), Some(body))
            .await
    }

    async fn draft(&self, body: Value) -> TestResponse {
        self.post("ai.assistant", "/api/ai/assistant/drafts", body)
            .await
    }

    async fn get(&self, screen: &'static str, uri: &str) -> Value {
        self.app.get(uri, &self.admin.on(screen)).await.body
    }
}

#[sqlx::test]
async fn spoken_task_becomes_a_draft_and_nothing_is_saved(db: PgPool) {
    let answer = json!({
        "kind": "task", "heard": "mai An cắt cỏ đồi 1", "hill": "đồi 1",
        "task": {
            "name": "Cắt cỏ", "kind": "mowing", "startDate": "2026-12-29", "endDate": "hôm nào đó",
            "workers": ["An", " "], "note": null,
            // Vật tư số 0 có thật, số 99 thì AI bịa
            "supplies": [{ "supply": 0, "quantity": 2.5 }, { "supply": 99, "quantity": 1 }],
        },
    });
    let assistant = Assistant::new(db, "khoa-gia", answer).await;
    let supply = json!({
        "name": "Xăng", "category": "other", "unit": "lít", "minQuantity": null,
        "quarantineDays": null, "isActive": true,
    });
    let supply = assistant
        .post("warehouse.stock", "/api/warehouse/stock/supplies", supply)
        .await
        .body;

    let response = assistant.draft(json!({ "audio": "UklGRg==" })).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    let draft = response.body;
    assert_eq!(draft["kind"], "task");
    assert_eq!(draft["heard"], "mai An cắt cỏ đồi 1");
    assert_eq!(draft["taskKind"], "mowing");
    assert!(draft["plotId"].is_string());
    assert_eq!(draft["startDate"], "2026-12-29");
    assert_eq!(draft["endDate"], Value::Null);
    assert_eq!(draft["workerNames"], json!(["An"]));
    assert_eq!(
        draft["supplies"],
        json!([{ "supplyId": supply["id"], "quantity": "2.5" }])
    );

    // Gửi đúng model mặc định, có ghi âm, có danh sách vật tư
    let (call, asked) = assistant.google.asked.lock().unwrap().take().unwrap();
    assert_eq!(call, "gemini-3.5-flash-lite:generateContent");
    let parts = &asked["contents"][0]["parts"];
    assert!(parts[0]["text"].as_str().unwrap().contains("0. Xăng (lít)"));
    assert_eq!(parts[1]["inlineData"]["mimeType"], "audio/wav");
    assert!(assistant.app.audit_actions("work_orders").await.is_empty());
}

#[sqlx::test]
async fn bill_goes_to_the_warehouse_and_expenses_once(db: PgPool) {
    let answer = json!({
        "kind": "bill",
        "bill": { "date": "2026-12-20", "total": 850000, "items": [
            { "name": "NPK", "category": "fertilizer", "supply": null, "quantity": 2, "unit": "bao",
              "unitPrice": 400000, "amount": 800000 },
            { "name": "Dây kẽm", "category": "lạ", "amount": 50000 },
        ] },
    });
    let assistant = Assistant::new(db, "khoa-gia", answer).await;
    let draft = assistant.draft(json!({ "photo": JPEG })).await.body;
    assert_eq!(draft["kind"], "bill");
    assert_eq!(draft["total"], "850000");
    assert_eq!(draft["items"][0]["unitPrice"], "400000");
    assert_eq!(draft["items"][1]["category"], "other");
    assert_eq!(draft["items"][1]["quantity"], Value::Null);

    let bill = json!({ "boughtOn": "2026-12-20", "items": [
        { "target": "stock", "requestId": test_id(1), "supplyId": null, "name": "NPK",
          "category": "fertilizer", "unit": "bao", "quantity": "2", "unitPrice": "400000" },
        { "target": "expense", "requestId": test_id(2), "name": "Dây kẽm", "amount": "50000" },
    ] });
    const BILLS: &str = "/api/ai/assistant/bills";
    for _ in 0..2 {
        let saved = assistant.post("ai.assistant", BILLS, bill.clone()).await;
        assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    }
    let stock = assistant
        .get("warehouse.stock", "/api/warehouse/stock")
        .await;
    assert_eq!(stock["supplies"].as_array().unwrap().len(), 1);
    assert_eq!(stock["supplies"][0]["quantity"], "2.000");
    assert_eq!(stock["value"]["total"], "800000");
    let uri = "/api/finance/expenses?from=2026-12-20&to=2026-12-20";
    let expenses = assistant.get("finance.expenses", uri).await;
    assert_eq!(expenses["items"].as_array().unwrap().len(), 1);
    assert_eq!(expenses["items"][0]["note"], "Dây kẽm");

    // Một dòng sai (đơn vị khác với Kho) thì cả hóa đơn không ghi
    let wrong = json!({ "boughtOn": "2026-12-20", "items": [
        { "target": "expense", "requestId": test_id(3), "name": "Đinh", "amount": "10000" },
        { "target": "stock", "requestId": test_id(4), "supplyId": null, "name": "npk",
          "category": "fertilizer", "unit": "kg", "quantity": "50", "unitPrice": null },
    ] });
    let refused = assistant.post("ai.assistant", BILLS, wrong).await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    let expenses = assistant.get("finance.expenses", uri).await;
    assert_eq!(expenses["items"].as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn saving_a_bill_needs_rights_on_each_part(db: PgPool) {
    let assistant = Assistant::new(db, "khoa-gia", json!({})).await;
    let phone = "0900000002";
    let user = assistant.app.create_user(&assistant.admin, phone).await;
    let permissions = json!({ "ai.assistant": rights(true, false, false, false) });
    assistant
        .app
        .create_group(&assistant.admin, "Chỉ nói AI", &[&user], permissions)
        .await;
    let caller = assistant.app.caller(phone).await.on("ai.assistant");
    let items = [
        json!({ "target": "expense", "requestId": test_id(1), "name": "Đinh", "amount": "10000" }),
        json!({ "target": "stock", "requestId": test_id(2), "supplyId": null, "name": "NPK",
                "category": "fertilizer", "unit": "bao", "quantity": "1", "unitPrice": null }),
    ];
    for item in items {
        let body = json!({ "boughtOn": "2026-12-20", "items": [item] });
        let uri = "/api/ai/assistant/bills";
        let refused = assistant
            .app
            .send(Method::POST, uri, Some(&caller), Some(body))
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
}

#[sqlx::test]
async fn label_and_model_of_each_task(db: PgPool) {
    let answer = json!({
        "name": "ABC 25EC", "ingredients": ["Abamectin ", "imidacloprid"], "quarantineDays": 0,
    });
    let assistant = Assistant::new(db, "khoa-gia", answer).await;

    // Đổi model đọc nhãn
    let admin = assistant.admin.on("settings.ai-models");
    let uri = "/api/settings/ai-models/label";
    for (model, status) in [
        ("gemini-a", StatusCode::NO_CONTENT),
        ("gemini-a/../x", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let body = json!({ "model": model });
        let saved = assistant
            .app
            .send(Method::PUT, uri, Some(&admin), Some(body))
            .await;
        assert_eq!(saved.status, status, "{}", saved.body);
    }
    let settings = assistant
        .get("settings.ai-models", "/api/settings/ai-models")
        .await;
    assert_eq!(settings["isEnabled"], true);
    assert_eq!(settings["available"], json!(["gemini-a", "gemini-b"]));
    assert_eq!(settings["models"][2]["model"], "gemini-a");

    let label = assistant
        .post(
            "warehouse.stock",
            "/api/ai/assistant/labels",
            json!({ "photo": JPEG }),
        )
        .await;
    assert_eq!(
        label.body,
        json!({
            "name": "ABC 25EC", "activeIngredients": "abamectin, imidacloprid",
            "quarantineDays": null,
        })
    );
    let (call, _) = assistant.google.asked.lock().unwrap().take().unwrap();
    assert_eq!(call, "gemini-a:generateContent");
}

#[sqlx::test]
async fn problems_are_explained(db: PgPool) {
    // Khóa sai
    let assistant = Assistant::new(db.clone(), "khoa-sai", json!({})).await;
    let refused = assistant.draft(json!({ "text": "cắt cỏ" })).await;
    assert_eq!(refused.status, StatusCode::SERVICE_UNAVAILABLE);
    let message = refused.body["message"].as_str().unwrap();
    assert!(message.contains("GEMINI_API_KEY"), "{message}");

    // Chưa có khóa, chưa nói gì, file không phải ghi âm
    let app = TestApp::new(db);
    let admin = app.caller(common::ADMIN_PHONE).await.on("ai.assistant");
    for (body, status) in [
        (json!({ "text": "cắt cỏ" }), StatusCode::SERVICE_UNAVAILABLE),
        (json!({ "text": " " }), StatusCode::UNPROCESSABLE_ENTITY),
        (json!({ "audio": "abcd" }), StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let uri = "/api/ai/assistant/drafts";
        let response = app.send(Method::POST, uri, Some(&admin), Some(body)).await;
        assert_eq!(response.status, status, "{}", response.body);
    }
}
