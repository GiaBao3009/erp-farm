//! Việc khoán xong thì tự ghi nhật ký canh tác.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Labor, TestResponse, test_id};

const STOCK: &str = "/api/warehouse/stock";

fn vn_today() -> String {
    let today = Utc::now() + TimeDelta::hours(7);
    today.date_naive().to_string()
}

struct Work {
    labor: Labor,
}

impl Work {
    async fn new(db: PgPool) -> Self {
        Self {
            labor: Labor::new(db).await,
        }
    }

    async fn add(&self, first_id: u8, names: &[&str], kind: &str) {
        let today = vn_today();
        let mut body = self.labor.task(first_id, names, &today, &today);
        body["taskKind"] = json!(kind);
        let created = self.labor.send(Method::POST, "", body).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }

    async fn id_of(&self, name: &str) -> String {
        let day = self.labor.day(&vn_today()).await;
        let item = day.iter().find(|item| item["workerName"] == name).unwrap();
        item["id"].as_str().unwrap().into()
    }

    async fn set_done(&self, name: &str, body: Value) -> TestResponse {
        let path = format!("/{}/done", self.id_of(name).await);
        self.labor.send(Method::PUT, &path, body).await
    }

    async fn done(&self, name: &str) {
        let response = self.set_done(name, json!({ "isDone": true })).await;
        assert_eq!(response.status, StatusCode::NO_CONTENT, "{}", response.body);
    }

    async fn question(&self, name: &str) -> Value {
        let id = self.id_of(name).await;
        let uri = format!("/api/labor/attendance/{id}/finish-question");
        self.labor.app.get(&uri, &self.labor.admin).await.body
    }

    /// Các dòng nhật ký, mới nhất trước.
    async fn logs(&self) -> Vec<Value> {
        let caller = self.labor.admin.on("farm.farm-logs");
        let body = self
            .labor
            .app
            .get("/api/farm/farm-logs", &caller)
            .await
            .body;
        body["items"].as_array().unwrap().clone()
    }

    async fn warehouse(&self, path: &str, body: Value) -> Value {
        let caller = self.labor.admin.on("warehouse.stock");
        let uri = format!("{STOCK}{path}");
        let response = self
            .labor
            .app
            .send(Method::POST, &uri, Some(&caller), Some(body))
            .await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
        response.body
    }

    /// 10 chai thuốc trong kho, cách ly 7 ngày.
    async fn pesticide(&self) -> String {
        let supply = json!({
            "name": "Thuốc A", "category": "pesticide", "unit": "chai",
            "minQuantity": null, "quarantineDays": 7, "isActive": true,
        });
        let created = self.warehouse("/supplies", supply).await;
        let id = created["id"].as_str().unwrap().to_string();
        let receipt = json!({
            "requestId": test_id(90), "supplyId": id, "quantity": "10",
            "unitPrice": null, "movedOn": vn_today(),
        });
        self.warehouse("/receipts", receipt).await;
        id
    }

    async fn stock(&self) -> Value {
        let caller = self.labor.admin.on("warehouse.stock");
        let body = self.labor.app.get(STOCK, &caller).await.body;
        body["supplies"][0]["quantity"].clone()
    }
}

#[sqlx::test]
async fn one_log_is_written_when_the_last_person_finishes(db: PgPool) {
    let work = Work::new(db).await;
    work.add(1, &["Tuấn", "An"], "mowing").await;

    // Người đầu xong thì chưa ghi. Bấm hai lần do mất sóng cũng chỉ một dòng
    work.done("Tuấn").await;
    assert!(work.logs().await.is_empty());
    assert_eq!(work.question("An").await["supplies"], Value::Null);
    work.done("An").await;
    work.done("An").await;
    let logs = work.logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0]["kind"], "mowing");
    assert_eq!(logs[0]["note"], "Cắt cỏ");
    assert_eq!(logs[0]["doneOn"], vn_today());
    assert_eq!(logs[0]["workers"], json!(["An", "Tuấn"]));

    // Đã ghi nhật ký thì không đổi lô, không xóa được
    let path = format!("/{}", work.id_of("An").await);
    let removed = work.labor.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(removed.status, StatusCode::CONFLICT);

    // Thêm người sau, xong thì vào chung dòng cũ
    work.add(3, &["Bình"], "mowing").await;
    work.done("Bình").await;
    let logs = work.logs().await;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0]["workers"], json!(["An", "Bình", "Tuấn"]));

    // Mở lại việc thì hủy dòng cũ, xong lại thì ghi dòng mới
    let reopened = work.set_done("An", json!({ "isDone": false })).await;
    assert_eq!(reopened.status, StatusCode::NO_CONTENT);
    assert_eq!(work.logs().await[0]["isCancelled"], true);
    work.done("An").await;
    let logs = work.logs().await;
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[0]["isCancelled"], false);
}

#[sqlx::test]
async fn supplies_are_asked_once_and_taken_from_the_warehouse(db: PgPool) {
    let work = Work::new(db).await;
    let supply = work.pesticide().await;
    work.add(1, &["Tuấn", "An"], "spraying").await;

    // Chỉ người cuối mới phải nhập
    assert_eq!(work.question("Tuấn").await["supplies"], Value::Null);
    work.done("Tuấn").await;
    let question = work.question("An").await;
    assert_eq!(question["kind"], "spraying");
    assert_eq!(question["supplies"][0]["id"], json!(supply));
    let missing = work.set_done("An", json!({ "isDone": true })).await;
    assert_eq!(missing.status, StatusCode::CONFLICT);

    // Kho không đủ thì việc vẫn chưa xong, không ghi gì
    let finish = |quantity: &str| {
        json!({ "isDone": true, "suppliesUsed": {
            "supplies": [{ "supplyId": supply, "quantity": quantity }], "quarantineDays": 7,
        }})
    };
    let too_much = work.set_done("An", finish("11")).await;
    assert_eq!(too_much.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(work.logs().await.is_empty());

    let done = work.set_done("An", finish("4")).await;
    assert_eq!(done.status, StatusCode::NO_CONTENT, "{}", done.body);
    assert_eq!(work.stock().await, "6.000");
    let logs = work.logs().await;
    assert_eq!(logs[0]["isQuarantined"], true);
    assert_eq!(logs[0]["supplies"][0]["quantity"], "4.000");

    // Mở lại việc của một người thì hàng trở lại kho
    work.set_done("Tuấn", json!({ "isDone": false })).await;
    assert_eq!(work.stock().await, "10.000");
}

#[sqlx::test]
async fn removing_the_last_unfinished_person_finishes_the_job(db: PgPool) {
    let work = Work::new(db).await;
    work.add(1, &["Tuấn", "An"], "mowing").await;
    work.done("Tuấn").await;
    let path = format!("/{}", work.id_of("An").await);
    let removed = work.labor.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    assert_eq!(work.logs().await[0]["workers"], json!(["Tuấn"]));

    // Việc có phân thuốc thì phải nhập lượng trước, không được ghi thiếu
    work.add(3, &["Bình", "Cường"], "fertilizing").await;
    work.done("Bình").await;
    let path = format!("/{}", work.id_of("Cường").await);
    let refused = work.labor.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(refused.status, StatusCode::CONFLICT);
    assert_eq!(work.labor.names(&vn_today()).await.len(), 3);
}
