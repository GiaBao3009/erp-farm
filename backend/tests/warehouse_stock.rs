mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const STOCK: &str = "/api/warehouse/stock";
const SUPPLIES: &str = "/api/warehouse/stock/supplies";
const RECEIPTS: &str = "/api/warehouse/stock/receipts";
const ISSUES: &str = "/api/warehouse/stock/issues";
const MOVEMENTS: &str = "/api/warehouse/stock/movements";

struct Warehouse {
    app: TestApp,
    admin: Caller,
    today: String,
}

impl Warehouse {
    async fn new(db: PgPool) -> Self {
        let today =
            sqlx::query_scalar("SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date::text")
                .fetch_one(&db)
                .await
                .unwrap();
        let app = TestApp::new(db);
        let admin = app.admin().await.on("warehouse.stock");
        Self { app, admin, today }
    }

    async fn post(&self, uri: &str, body: Value) -> TestResponse {
        self.app
            .send(Method::POST, uri, Some(&self.admin), Some(body))
            .await
    }

    async fn supply(&self, name: &str, min_quantity: Value) -> String {
        let response = self.post(SUPPLIES, supply(name, min_quantity)).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
        response.body["id"].as_str().unwrap().into()
    }

    fn receipt(&self, request: u8, supply_id: &str, quantity: &str, unit_price: Value) -> Value {
        json!({
            "requestId": test_id(request), "supplyId": supply_id, "quantity": quantity,
            "unitPrice": unit_price, "movedOn": self.today,
        })
    }

    fn issue(&self, request: u8, supply_id: &str, quantity: &str) -> Value {
        json!({
            "requestId": test_id(request), "supplyId": supply_id, "quantity": quantity,
            "plotId": null, "movedOn": self.today,
        })
    }

    async fn overview(&self) -> Value {
        let response = self.app.get(STOCK, &self.admin).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    }

    /// Hủy phiếu mới nhất trên sổ kho.
    async fn reverse_latest(&self) -> TestResponse {
        let page = self.app.get(MOVEMENTS, &self.admin).await.body;
        let id = page["items"][0]["id"].as_str().unwrap();
        self.reverse(id).await
    }

    async fn reverse(&self, id: &str) -> TestResponse {
        let uri = format!("{MOVEMENTS}/{id}/reversal");
        self.app
            .send(Method::POST, &uri, Some(&self.admin), None)
            .await
    }
}

fn supply(name: &str, min_quantity: Value) -> Value {
    json!({
        "name": name, "category": "fertilizer", "unit": "kg",
        "minQuantity": min_quantity, "isActive": true,
    })
}

#[sqlx::test]
async fn receipts_and_issues_change_the_stock(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", json!("100")).await;

    let plots = warehouse
        .app
        .get("/api/warehouse/stock/plots", &warehouse.admin)
        .await
        .body;
    let received = warehouse.receipt(1, &id, "120.5", json!("16000"));
    assert_eq!(
        warehouse.post(RECEIPTS, received).await.status,
        StatusCode::CREATED
    );
    assert_eq!(warehouse.overview().await["supplies"][0]["isLow"], false);

    let mut issued = warehouse.issue(2, &id, "20.5");
    issued["plotId"] = plots[0]["id"].clone();
    assert_eq!(
        warehouse.post(ISSUES, issued).await.status,
        StatusCode::CREATED
    );

    // Còn đúng mức tối thiểu thì chưa báo, xuống dưới mới báo
    let overview = warehouse.overview().await;
    assert_eq!(overview["supplies"][0]["quantity"], "100.000");
    assert_eq!(overview["supplies"][0]["isLow"], false);
    assert_eq!(overview["receiptsToday"], 1);
    assert_eq!(overview["issuesToday"], 1);
    warehouse
        .post(ISSUES, warehouse.issue(3, &id, "0.001"))
        .await;
    assert_eq!(warehouse.overview().await["supplies"][0]["isLow"], true);

    // Sổ kho: mới nhất đứng trước, có đồi đã dùng
    let page = warehouse.app.get(MOVEMENTS, &warehouse.admin).await.body;
    assert_eq!(page["items"][0]["kind"], "issue");
    assert_eq!(page["items"][0]["hillName"], Value::Null);
    assert_eq!(page["items"][1]["hillName"], plots[0]["hillName"]);
    assert_eq!(page["items"][2]["unitPrice"], "16000.00");
}

#[sqlx::test]
async fn cannot_issue_more_than_the_stock(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "1.5", Value::Null))
        .await;

    let response = warehouse
        .post(ISSUES, warehouse.issue(2, &id, "1.501"))
        .await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response.body["message"], "NPK: trong kho chỉ còn 1,5 kg");
    assert_eq!(
        warehouse.overview().await["supplies"][0]["quantity"],
        "1.500"
    );
}

#[sqlx::test]
async fn two_issues_at_once_cannot_make_the_stock_negative(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "10", Value::Null))
        .await;

    let (first, second) = tokio::join!(
        warehouse.post(ISSUES, warehouse.issue(2, &id, "8")),
        warehouse.post(ISSUES, warehouse.issue(3, &id, "8")),
    );

    let mut statuses = [first.status, second.status];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::CREATED, StatusCode::UNPROCESSABLE_ENTITY]
    );
    assert_eq!(
        warehouse.overview().await["supplies"][0]["quantity"],
        "2.000"
    );
}

#[sqlx::test]
async fn sending_twice_is_recorded_once(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "10", Value::Null))
        .await;

    // Lần gửi lại vẫn thành công dù trong kho không còn đủ cho lần thứ hai
    let issue = warehouse.issue(2, &id, "8");
    for _ in 0..2 {
        let response = warehouse.post(ISSUES, issue.clone()).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    }
    let changed = warehouse.post(ISSUES, warehouse.issue(2, &id, "1")).await;

    assert_eq!(changed.status, StatusCode::CONFLICT);
    assert_eq!(
        warehouse.overview().await["supplies"][0]["quantity"],
        "2.000"
    );
}

#[sqlx::test]
async fn a_wrong_movement_is_reversed_not_deleted(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "10", json!("5000")))
        .await;
    let page = warehouse.app.get(MOVEMENTS, &warehouse.admin).await.body;
    let receipt_id = page["items"][0]["id"].as_str().unwrap().to_string();
    warehouse.post(ISSUES, warehouse.issue(2, &id, "4")).await;

    // Đã xuất bớt thì phải hủy phiếu xuất trước
    assert_eq!(
        warehouse.reverse(&receipt_id).await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        warehouse.reverse_latest().await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        warehouse.reverse_latest().await.status,
        StatusCode::CONFLICT
    );
    assert_eq!(
        warehouse.overview().await["supplies"][0]["quantity"],
        "10.000"
    );
    assert_eq!(
        warehouse.reverse(&receipt_id).await.status,
        StatusCode::NO_CONTENT
    );

    // Phiếu đã hủy vẫn nằm trên sổ, không tính vào số phiếu trong ngày và giá mua
    let overview = warehouse.overview().await;
    assert_eq!(overview["supplies"][0]["quantity"], "0");
    assert_eq!(overview["supplies"][0]["value"], Value::Null);
    assert_eq!(overview["receiptsToday"], 0);
    assert_eq!(overview["issuesToday"], 0);
    let page = warehouse.app.get(MOVEMENTS, &warehouse.admin).await.body;
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|item| item["isReversed"] == true));
}

#[sqlx::test]
async fn stock_value_is_first_in_first_out(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let npk = warehouse.supply("NPK", Value::Null).await;
    let sprayer = warehouse.supply("Bình phun", Value::Null).await;
    for receipt in [
        warehouse.receipt(1, &npk, "50", json!("14000")),
        warehouse.receipt(2, &npk, "50", json!("16000")),
        warehouse.receipt(3, &sprayer, "2", Value::Null),
    ] {
        warehouse.post(RECEIPTS, receipt).await;
    }
    let npk_value = async || {
        let overview = warehouse.overview().await;
        let supplies = overview["supplies"].as_array().unwrap();
        let npk = supplies.iter().find(|item| item["name"] == "NPK").unwrap();
        assert_eq!(overview["value"]["total"], npk["value"]);
        npk["value"].clone()
    };

    // Chưa dùng: 50 x 14.000 + 50 x 16.000. Bình phun chưa ghi giá thì không tính, chỉ báo
    assert_eq!(npk_value().await, "1500000");
    assert_eq!(warehouse.overview().await["value"]["unpricedCount"], 1);

    // Dùng 30 kg thì trừ vào lần mua đầu: 20 x 14.000 + 50 x 16.000
    warehouse.post(ISSUES, warehouse.issue(4, &npk, "30")).await;
    assert_eq!(npk_value().await, "1080000");

    // Dùng tiếp 30 kg: hết lần đầu, còn 40 x 16.000
    warehouse.post(ISSUES, warehouse.issue(5, &npk, "30")).await;
    assert_eq!(npk_value().await, "640000");

    // Mua thêm: 40 x 16.000 + 0,505 x 14.001 = 647.070,505 làm tròn lên
    warehouse
        .post(
            RECEIPTS,
            warehouse.receipt(6, &npk, "0.505", json!("14001")),
        )
        .await;
    assert_eq!(npk_value().await, "647071");

    // Ghi bù lần mua của ngày cũ hơn thì hàng đó coi như đã dùng trước,
    // còn 50 kg giá 16.000 và 0,505 kg giá 14.001
    let mut older = warehouse.receipt(7, &npk, "10", json!("1000"));
    older["movedOn"] = json!("2026-01-01");
    warehouse.post(RECEIPTS, older).await;
    assert_eq!(npk_value().await, "807071");
}

#[sqlx::test]
async fn low_supplies_are_shown_on_the_dashboard(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    warehouse.supply("NPK", json!("5")).await;
    warehouse.supply("Dây buộc", Value::Null).await;

    let dashboard = warehouse
        .app
        .get(
            "/api/overview/dashboard",
            &warehouse.admin.on("overview.dashboard"),
        )
        .await
        .body;

    let low = dashboard["lowSupplies"].as_array().unwrap();
    assert_eq!(low.len(), 1);
    assert_eq!(low[0]["name"], "NPK");
    assert_eq!(low[0]["quantity"], "0");
}

#[sqlx::test]
async fn supplies_can_be_edited_and_hidden(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    let uri = format!("{SUPPLIES}/{id}");
    let send = |method, body| {
        warehouse
            .app
            .send(method, &uri, Some(&warehouse.admin), body)
    };

    let duplicate = warehouse.post(SUPPLIES, supply("npk", Value::Null)).await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);

    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "1", Value::Null))
        .await;
    let mut other_unit = supply("NPK", Value::Null);
    other_unit["unit"] = json!("bao");
    let changed = send(Method::PUT, Some(other_unit)).await;
    assert_eq!(changed.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        send(Method::DELETE, None).await.status,
        StatusCode::CONFLICT
    );

    let mut hidden = supply("NPK 16-16-8", json!("5"));
    hidden["isActive"] = json!(false);
    assert_eq!(send(Method::PUT, Some(hidden)).await.status, StatusCode::OK);
    let saved = &warehouse.overview().await["supplies"][0];
    assert_eq!(saved["name"], "NPK 16-16-8");
    assert_eq!(saved["isLow"], false);
}

#[sqlx::test]
async fn bad_input_is_rejected(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    let mut future = warehouse.receipt(1, &id, "1", Value::Null);
    future["movedOn"] = json!("2999-01-01");

    for body in [
        future,
        warehouse.receipt(1, &id, "0", Value::Null),
        warehouse.receipt(1, &id, "1", json!("0")),
        warehouse.receipt(1, &id, "1", json!("0.5")),
        warehouse.receipt(1, &test_id(9), "1", Value::Null),
    ] {
        let response = warehouse.post(RECEIPTS, body).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let blank = warehouse.post(SUPPLIES, supply("  ", Value::Null)).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn money_is_hidden_without_the_price_permission(db: PgPool) {
    let warehouse = Warehouse::new(db).await;
    let id = warehouse.supply("NPK", Value::Null).await;
    warehouse
        .post(RECEIPTS, warehouse.receipt(1, &id, "10", json!("5000")))
        .await;
    let user = warehouse
        .app
        .create_user(&warehouse.admin, "0900000002")
        .await;
    warehouse
        .app
        .create_group(
            &warehouse.admin,
            "Tổ trưởng",
            &[&user],
            json!({ "warehouse.stock": rights(true, true, false, false) }),
        )
        .await;
    let leader = warehouse
        .app
        .caller("0900000002")
        .await
        .on("warehouse.stock");

    let overview = warehouse.app.get(STOCK, &leader).await.body;
    assert_eq!(overview["value"], Value::Null);
    assert_eq!(overview["supplies"][0]["value"], Value::Null);
    let page = warehouse.app.get(MOVEMENTS, &leader).await.body;
    assert_eq!(page["items"][0]["unitPrice"], Value::Null);

    // Ghi số lượng thì được, ghi giá hay hủy phiếu thì không
    let send = |uri: String, body| {
        let leader = &leader;
        let app = &warehouse.app;
        async move {
            app.send(Method::POST, &uri, Some(leader), body)
                .await
                .status
        }
    };
    let priced = warehouse.receipt(2, &id, "1", json!("5000"));
    let unpriced = warehouse.receipt(2, &id, "1", Value::Null);
    let movement_id = page["items"][0]["id"].as_str().unwrap();
    assert_eq!(
        send(RECEIPTS.into(), Some(priced)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(RECEIPTS.into(), Some(unpriced)).await,
        StatusCode::CREATED
    );
    assert_eq!(
        send(format!("{MOVEMENTS}/{movement_id}/reversal"), None).await,
        StatusCode::FORBIDDEN
    );
}

#[sqlx::test]
async fn other_screens_cannot_open_the_warehouse(db: PgPool) {
    let warehouse = Warehouse::new(db).await;

    let response = warehouse
        .app
        .get(STOCK, &warehouse.admin.on("farm.plots"))
        .await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}
