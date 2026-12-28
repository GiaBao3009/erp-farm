mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const LOGS: &str = "/api/farm/farm-logs";
const STOCK: &str = "/api/warehouse/stock";

struct Farm {
    app: TestApp,
    admin: Caller,
    plot_id: Value,
}

fn vn_day(offset: i64) -> String {
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    (today + TimeDelta::days(offset)).to_string()
}

impl Farm {
    async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let admin = app.admin().await.on("farm.farm-logs");
        let options = app.get(&format!("{LOGS}/options"), &admin).await;
        assert_eq!(options.status, StatusCode::OK, "{}", options.body);
        let plot_id = options.body["plots"][0]["id"].clone();
        Self {
            app,
            admin,
            plot_id,
        }
    }

    async fn post(&self, uri: &str, body: Value) -> TestResponse {
        self.app
            .send(Method::POST, uri, Some(&self.admin), Some(body))
            .await
    }

    /// Tạo một loại thuốc và nhập sẵn vào kho.
    async fn pesticide(&self, request: u8, name: &str, quantity: &str) -> String {
        let warehouse = self.admin.on("warehouse.stock");
        let supply = json!({
            "name": name, "category": "pesticide", "unit": "chai",
            "minQuantity": null, "quarantineDays": 7, "isActive": true,
        });
        let uri = format!("{STOCK}/supplies");
        let created = self
            .app
            .send(Method::POST, &uri, Some(&warehouse), Some(supply))
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
        let id = created.body["id"].as_str().unwrap().to_string();
        let receipt = json!({
            "requestId": test_id(request), "supplyId": id, "quantity": quantity,
            "unitPrice": null, "movedOn": vn_day(-30),
        });
        let uri = format!("{STOCK}/receipts");
        let received = self
            .app
            .send(Method::POST, &uri, Some(&warehouse), Some(receipt))
            .await;
        assert_eq!(received.status, StatusCode::CREATED, "{}", received.body);
        id
    }

    fn spraying(&self, request: u8, day: i64, supplies: &[(&str, &str)]) -> Value {
        let supplies: Vec<_> = supplies
            .iter()
            .map(|(id, quantity)| json!({ "supplyId": id, "quantity": quantity }))
            .collect();
        json!({
            "requestId": test_id(request), "kind": "spraying", "plotId": self.plot_id,
            "doneOn": vn_day(day), "quarantineDays": 7, "note": "", "supplies": supplies,
        })
    }

    async fn stock_of(&self, name: &str) -> Value {
        let body = self
            .app
            .get(STOCK, &self.admin.on("warehouse.stock"))
            .await
            .body;
        let supplies = body["supplies"].as_array().unwrap();
        supplies.iter().find(|item| item["name"] == name).unwrap()["quantity"].clone()
    }

    async fn first_log(&self) -> Value {
        self.app.get(LOGS, &self.admin).await.body["items"][0].clone()
    }

    async fn cancel(&self, id: &Value) -> TestResponse {
        let uri = format!("{LOGS}/{}/cancellation", id.as_str().unwrap());
        self.app
            .send(Method::POST, &uri, Some(&self.admin), None)
            .await
    }
}

#[sqlx::test]
async fn a_log_takes_supplies_from_the_warehouse_and_gives_them_back(db: PgPool) {
    let farm = Farm::new(db).await;
    let first = farm.pesticide(1, "Thuốc A", "10").await;
    let second = farm.pesticide(2, "Thuốc B", "5").await;

    // Gửi hai lần do mất sóng thì chỉ trừ một lần
    let log = farm.spraying(3, 0, &[(&first, "2.5"), (&second, "5")]);
    for _ in 0..2 {
        let response = farm.post(LOGS, log.clone()).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    }
    assert_eq!(farm.stock_of("Thuốc A").await, "7.500");
    assert_eq!(farm.stock_of("Thuốc B").await, "0");
    let changed = farm.spraying(3, 0, &[(&first, "1")]);
    assert_eq!(farm.post(LOGS, changed).await.status, StatusCode::CONFLICT);

    let saved = farm.first_log().await;
    assert_eq!(saved["supplies"][0]["name"], "Thuốc A");
    assert_eq!(saved["supplies"][1]["quantity"], "5.000");
    assert_eq!(saved["quarantineUntil"], vn_day(7));

    // Phiếu xuất của nhật ký không hủy được ở Sổ kho
    let warehouse = farm.admin.on("warehouse.stock");
    let movements = farm
        .app
        .get(&format!("{STOCK}/movements"), &warehouse)
        .await
        .body;
    assert_eq!(movements["items"][0]["isFromFarmLog"], true);
    let uri = format!(
        "{STOCK}/movements/{}/reversal",
        movements["items"][0]["id"].as_str().unwrap()
    );
    let reversed = farm
        .app
        .send(Method::POST, &uri, Some(&warehouse), None)
        .await;
    assert_eq!(reversed.status, StatusCode::CONFLICT);

    // Hủy nhật ký thì hàng trở lại kho, chỉ hủy được một lần
    assert_eq!(
        farm.cancel(&saved["id"]).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(farm.cancel(&saved["id"]).await.status, StatusCode::CONFLICT);
    assert_eq!(farm.stock_of("Thuốc A").await, "10.000");
    assert_eq!(farm.stock_of("Thuốc B").await, "5.000");
    let cancelled = farm.first_log().await;
    assert_eq!(cancelled["isCancelled"], true);
    assert_eq!(cancelled["isQuarantined"], false);

    // Mọi lần ghi và hủy đều có trong lịch sử, gửi trùng thì không ghi thêm
    assert_eq!(
        farm.app.audit_actions("farm_logs").await,
        ["create", "cancel"]
    );
    assert_eq!(
        farm.app.audit_actions("stock_movements").await,
        ["create", "create", "create", "create", "cancel", "cancel"]
    );
}

#[sqlx::test]
async fn nothing_is_saved_when_one_supply_is_short(db: PgPool) {
    let farm = Farm::new(db).await;
    let first = farm.pesticide(1, "Thuốc A", "10").await;
    let second = farm.pesticide(2, "Thuốc B", "1").await;

    let response = farm
        .post(LOGS, farm.spraying(3, 0, &[(&first, "2"), (&second, "2")]))
        .await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.body["message"],
        "Thuốc B: trong kho chỉ còn 1 chai"
    );
    assert_eq!(farm.stock_of("Thuốc A").await, "10.000");
    assert_eq!(farm.first_log().await, Value::Null);
}

#[sqlx::test]
async fn quarantine_ends_after_the_given_days(db: PgPool) {
    let farm = Farm::new(db).await;
    // Phun 7 ngày trước, cách ly 7 ngày: hôm nay đã hết. Phun 6 ngày trước: còn tới mai
    farm.post(LOGS, farm.spraying(1, -7, &[])).await;
    let ended = farm.first_log().await;
    assert_eq!(ended["quarantineUntil"], vn_day(0));
    assert_eq!(ended["isQuarantined"], false);

    farm.post(LOGS, farm.spraying(2, -6, &[])).await;
    let active = farm.first_log().await;
    assert_eq!(active["quarantineUntil"], vn_day(1));
    assert_eq!(active["isQuarantined"], true);
}

#[sqlx::test]
async fn logs_are_filtered_by_plot(db: PgPool) {
    let farm = Farm::new(db).await;
    farm.post(LOGS, farm.spraying(1, 0, &[])).await;
    // Xử lý ra hoa cũng dùng thuốc nên có ngày cách ly
    let mut flowering = farm.spraying(2, 0, &[]);
    flowering["kind"] = json!("flower_treatment");
    let created = farm.post(LOGS, flowering).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);

    let count = async |query: String| {
        let body = farm
            .app
            .get(&format!("{LOGS}?{query}"), &farm.admin)
            .await
            .body;
        body["items"].as_array().unwrap().len()
    };
    let plot_id = farm.plot_id.as_str().unwrap();
    assert_eq!(count(format!("page=1&plotId={plot_id}")).await, 2);
    assert_eq!(count(format!("plotId={}", test_id(9))).await, 0);
}

#[sqlx::test]
async fn bad_input_is_rejected(db: PgPool) {
    let farm = Farm::new(db).await;
    let id = farm.pesticide(1, "Thuốc A", "10").await;
    let with = |key: &str, value: Value| {
        let mut log = farm.spraying(2, 0, &[(&id, "1")]);
        log[key] = value;
        log
    };

    for log in [
        with("doneOn", json!(vn_day(1))),
        with("quarantineDays", json!(0)),
        with("plotId", json!(test_id(9))),
        // Tưới thì không có ngày cách ly
        with("kind", json!("watering")),
        farm.spraying(2, 0, &[(&id, "1"), (&id, "2")]),
        farm.spraying(2, 0, &[(&id, "0")]),
    ] {
        let response = farm.post(LOGS, log).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert_eq!(farm.stock_of("Thuốc A").await, "10.000");
}

#[sqlx::test]
async fn cancelling_needs_its_own_right(db: PgPool) {
    let farm = Farm::new(db).await;
    let user = farm.app.create_user(&farm.admin, "0900000002").await;
    farm.app
        .create_group(
            &farm.admin,
            "Tổ trưởng",
            &[&user],
            json!({ "farm.farm-logs": rights(true, true, false, false) }),
        )
        .await;
    let leader = farm.app.caller("0900000002").await.on("farm.farm-logs");

    let log = farm.spraying(1, 0, &[]);
    let created = farm
        .app
        .send(Method::POST, LOGS, Some(&leader), Some(log))
        .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let id = farm.first_log().await["id"].as_str().unwrap().to_string();
    let uri = format!("{LOGS}/{id}/cancellation");
    let cancelled = farm.app.send(Method::POST, &uri, Some(&leader), None).await;
    assert_eq!(cancelled.status, StatusCode::FORBIDDEN);
    let other = farm.app.get(LOGS, &leader.on("farm.plots")).await;
    assert_eq!(other.status, StatusCode::FORBIDDEN);
}
