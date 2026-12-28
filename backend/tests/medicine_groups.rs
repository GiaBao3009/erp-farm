//! Nhóm thuốc IRAC, FRAC và vật tư dự kiến của việc.
mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Labor, TestResponse, test_id};

const STOCK: &str = "/api/warehouse/stock";
/// Ba byte đầu của mọi ảnh JPEG, đủ để qua bước kiểm tra
const JPEG: &str = "/9j/";

fn vn_today() -> String {
    let today = Utc::now() + TimeDelta::hours(7);
    today.date_naive().to_string()
}

fn medicine(name: &str, groups: &[&str]) -> Value {
    json!({
        "name": name, "category": "pesticide", "unit": "chai", "minQuantity": null,
        "quarantineDays": 7, "isActive": true, "activeIngredients": "imidacloprid",
        "pests": ["thrips", "aphid"], "moaGroups": groups,
    })
}

struct Farm {
    labor: Labor,
}

impl Farm {
    async fn new(db: PgPool) -> Self {
        Self {
            labor: Labor::new(db).await,
        }
    }

    async fn send(
        &self,
        screen: &'static str,
        method: Method,
        uri: &str,
        body: Value,
    ) -> TestResponse {
        let caller = self.labor.admin.on(screen);
        let app = &self.labor.app;
        app.send(method, uri, Some(&caller), Some(body)).await
    }

    async fn get(&self, screen: &'static str, uri: &str) -> Value {
        let caller = self.labor.admin.on(screen);
        self.labor.app.get(uri, &caller).await.body
    }

    async fn save(&self, supply: Value) -> TestResponse {
        let uri = format!("{STOCK}/supplies");
        self.send("warehouse.stock", Method::POST, &uri, supply)
            .await
    }

    /// Thuốc có sẵn 10 chai trong kho.
    async fn stocked(&self, name: &str, groups: &[&str], request: u8) -> String {
        let created = self.save(medicine(name, groups)).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
        let id = created.body["id"].as_str().unwrap().to_string();
        let receipt = json!({
            "requestId": test_id(request), "supplyId": id, "quantity": "10",
            "unitPrice": null, "movedOn": vn_today(),
        });
        let uri = format!("{STOCK}/receipts");
        let received = self
            .send("warehouse.stock", Method::POST, &uri, receipt)
            .await;
        assert_eq!(received.status, StatusCode::CREATED, "{}", received.body);
        id
    }
}

#[sqlx::test]
async fn medicine_keeps_ingredients_pests_groups_and_photo(db: PgPool) {
    let farm = Farm::new(db).await;
    let mut supply = medicine("Thuốc A", &["irac 4a ", "IRAC 3A", "IRAC 4A"]);
    supply["photo"] = json!(JPEG);
    let created = farm.save(supply).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["moaGroups"], json!(["IRAC 3A", "IRAC 4A"]));
    assert_eq!(created.body["pests"], json!(["aphid", "thrips"]));
    assert!(created.body["photoAt"].is_string());

    // Sửa mà không gửi ảnh thì giữ ảnh cũ, gửi chuỗi trống thì bỏ ảnh
    let id = created.body["id"].as_str().unwrap();
    let uri = format!("{STOCK}/supplies/{id}");
    let mut supply = medicine("Thuốc A", &["IRAC 4A"]);
    let kept = farm
        .send("warehouse.stock", Method::PUT, &uri, supply.clone())
        .await;
    assert_eq!(kept.body["photoAt"], created.body["photoAt"]);
    supply["photo"] = json!("");
    let removed = farm
        .send("warehouse.stock", Method::PUT, &uri, supply)
        .await;
    assert_eq!(removed.body["photoAt"], Value::Null);

    // Nhóm viết sai dạng, mã sâu bệnh lạ, hoặc phân bón có nhóm thuốc thì không nhận
    let mut wrong_pest = medicine("Thuốc B", &[]);
    wrong_pest["pests"] = json!(["dragon"]);
    let mut fertilizer = medicine("Phân B", &["IRAC 4A"]);
    fertilizer["category"] = json!("fertilizer");
    fertilizer["quarantineDays"] = Value::Null;
    for wrong in [medicine("Thuốc B", &["nhóm 4"]), wrong_pest, fertilizer] {
        let response = farm.save(wrong).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Bảng tra hoạt chất
    let list = farm
        .get("warehouse.stock", &format!("{STOCK}/moa-ingredients"))
        .await;
    let group_of = |name: &str| {
        let items = list.as_array().unwrap();
        items.iter().find(|item| item["name"] == name).unwrap()["moaGroup"].clone()
    };
    assert_eq!(group_of("imidacloprid"), "IRAC 4A");
    assert_eq!(group_of("mancozeb"), "FRAC M03");
}

#[sqlx::test]
async fn log_knows_the_groups_and_the_last_spray_of_each_hill(db: PgPool) {
    let farm = Farm::new(db).await;
    let first = farm.stocked("Thuốc A", &["IRAC 4A"], 90).await;
    let second = farm.stocked("Thuốc B", &["IRAC 6"], 91).await;
    let log = |request: u8, supply: &str| {
        json!({
            "requestId": test_id(request), "kind": "spraying", "plotId": farm.labor.plot_id,
            "doneOn": vn_today(), "quarantineDays": null, "note": "",
            "supplies": [{ "supplyId": supply, "quantity": "1" }],
        })
    };
    const LOGS: &str = "/api/farm/farm-logs";
    for body in [log(1, &first), log(2, &second)] {
        let saved = farm.send("farm.farm-logs", Method::POST, LOGS, body).await;
        assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    }
    let logs = farm.get("farm.farm-logs", LOGS).await;
    assert_eq!(
        logs["items"][0]["supplies"][0]["moaGroups"],
        json!(["IRAC 6"])
    );

    // Chỉ lấy lần phun liền trước
    let last = || async {
        let options = farm.get("farm.farm-logs", &format!("{LOGS}/options")).await;
        options["lastSprays"].clone()
    };
    let sprays = last().await;
    assert_eq!(sprays.as_array().unwrap().len(), 1);
    assert_eq!(sprays[0]["plotId"], farm.labor.plot_id);
    assert_eq!(sprays[0]["moaGroups"], json!(["IRAC 6"]));

    // Hủy lần đó thì lùi về lần trước nữa
    let id = logs["items"][0]["id"].as_str().unwrap();
    let uri = format!("{LOGS}/{id}/cancellation");
    farm.send("farm.farm-logs", Method::POST, &uri, Value::Null)
        .await;
    assert_eq!(last().await[0]["moaGroups"], json!(["IRAC 4A"]));
}

#[sqlx::test]
async fn planned_supplies_are_shared_and_only_taken_when_work_is_done(db: PgPool) {
    let farm = Farm::new(db).await;
    let supply = farm.stocked("Thuốc A", &["IRAC 4A"], 90).await;
    let today = vn_today();
    // Việc khác, bình thường không hỏi phân thuốc, nhưng có ghi vật tư dự kiến thì phải hỏi
    let mut task = farm.labor.task(1, &["Tuấn", "An"], &today, &today);
    task["taskKind"] = json!("other");
    task["supplies"] = json!([{ "supplyId": supply, "quantity": "2.5" }]);
    task["photo"] = json!({ "replace": { "photo": JPEG, "thumbnail": JPEG } });
    // Mất sóng gửi lại thì không thành hai bản
    for _ in 0..2 {
        let created = farm.labor.send(Method::POST, "", task.clone()).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }
    let day = farm.labor.day(&today).await;
    assert_eq!(day.len(), 2);
    assert_eq!(day[0]["supplies"], day[1]["supplies"]);
    assert_eq!(day[0]["supplies"][0]["name"], "Thuốc A");
    assert_eq!(day[0]["supplies"][0]["quantity"], "2.500");
    assert_eq!(day[0]["photoId"], day[1]["photoId"]);
    let photo = format!(
        "/api/labor/attendance/photos/{}?isSmall=true",
        day[0]["photoId"].as_str().unwrap()
    );
    let response = farm.labor.app.get(&photo, &farm.labor.admin).await;
    assert_eq!(response.status, StatusCode::OK);

    // Xem một việc thì có đủ người làm chung, để bấm Giao lại
    let an = farm.labor.work_id(&today, "An").await;
    let detail = farm
        .get("labor.attendance", &format!("/api/labor/attendance/{an}"))
        .await;
    let names: Vec<_> = detail["coworkers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|worker| worker["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["An", "Tuấn"]);
    assert_eq!(detail["supplies"][0]["quantity"], "2.500");

    // Sửa của một người thì cả nhóm đổi theo. Bỏ ảnh thì xóa ảnh
    task["supplies"] = json!([{ "supplyId": supply, "quantity": "3" }]);
    task["photo"] = json!("remove");
    let updated = farm
        .labor
        .send(Method::PUT, &format!("/{an}"), task.clone())
        .await;
    assert_eq!(updated.status, StatusCode::NO_CONTENT, "{}", updated.body);
    let day = farm.labor.day(&today).await;
    assert_eq!(day[0]["supplies"][0]["quantity"], "3.000");
    assert_eq!(day[1]["supplies"][0]["quantity"], "3.000");
    let response = farm.labor.app.get(&photo, &farm.labor.admin).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);

    // Giao việc chưa trừ kho
    let quantity = || async {
        let stock = farm.get("warehouse.stock", STOCK).await;
        stock["supplies"][0]["quantity"].clone()
    };
    assert_eq!(quantity().await, "10.000");

    // Người cuối bấm xong mới hỏi, có sẵn lượng dự kiến
    let done = |id: String, body: Value| {
        let farm = &farm;
        async move {
            let path = format!("/{id}/done");
            farm.labor.send(Method::PUT, &path, body).await
        }
    };
    let tuan = farm.labor.work_id(&today, "Tuấn").await;
    let first = done(tuan, json!({ "isDone": true })).await;
    assert_eq!(first.status, StatusCode::NO_CONTENT);
    let uri = format!("/api/labor/attendance/{an}/finish-question");
    let question = farm.get("labor.attendance", &uri).await;
    assert_eq!(question["planned"][0]["quantity"], "3.000");
    assert!(question["supplies"].is_array());
    let blocked = done(an.clone(), json!({ "isDone": true })).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);

    // Dùng thật bao nhiêu thì trừ bấy nhiêu
    let used = json!({
        "isDone": true,
        "suppliesUsed": {
            "supplies": [{ "supplyId": supply, "quantity": "4" }], "quarantineDays": null,
        },
    });
    let last = done(an, used).await;
    assert_eq!(last.status, StatusCode::NO_CONTENT, "{}", last.body);
    assert_eq!(quantity().await, "6.000");
}

#[sqlx::test]
async fn work_on_all_hills_is_one_log_that_counts_for_every_hill(db: PgPool) {
    let farm = Farm::new(db).await;
    let supply = farm.stocked("Thuốc A", &["IRAC 4A"], 90).await;
    let today = vn_today();
    let options = farm
        .get("labor.attendance", "/api/labor/attendance/options")
        .await;
    let plots = options["plots"].as_array().unwrap();
    let active: Vec<_> = plots
        .iter()
        .filter(|plot| plot["isActive"] == true)
        .collect();
    assert!(active.len() > 1 && active.len() < plots.len());

    // Quên gửi đồi thì báo lỗi, không hiểu nhầm thành tất cả các đồi
    let mut task = farm.labor.task(1, &["Tuấn", "An"], &today, &today);
    task["taskKind"] = json!("spraying");
    task.as_object_mut().unwrap().remove("plotId");
    let missing = farm.labor.send(Method::POST, "", task.clone()).await;
    assert_eq!(missing.status, StatusCode::UNPROCESSABLE_ENTITY);
    task["plotId"] = Value::Null;
    let saved = farm.labor.send(Method::POST, "", task).await;
    assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    let day = farm.labor.day(&today).await;
    assert_eq!(day.len(), 2);
    assert_eq!(day[0]["hillName"], Value::Null);

    // Hai người chung một việc: người cuối xong mới hỏi lượng, trừ kho và ghi nhật ký một lần
    let used = json!({
        "supplies": [{ "supplyId": supply, "quantity": "3" }], "quarantineDays": 7,
    });
    for (item, used) in day.iter().zip([Value::Null, used]) {
        let path = format!("/{}/done", item["id"].as_str().unwrap());
        let body = json!({ "isDone": true, "suppliesUsed": used });
        let done = farm.labor.send(Method::PUT, &path, body).await;
        assert_eq!(done.status, StatusCode::NO_CONTENT, "{}", done.body);
    }

    // Lọc đồi nào cũng thấy đúng một dòng chung đó
    for uri in [
        "/api/farm/farm-logs".to_string(),
        format!(
            "/api/farm/farm-logs?plotId={}",
            active[1]["id"].as_str().unwrap()
        ),
    ] {
        let logs = farm.get("farm.farm-logs", &uri).await;
        let items = logs["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["hillName"], Value::Null);
        assert_eq!(items[0]["workers"], json!(["An", "Tuấn"]));
    }

    // Lần phun trước và ngày cách ly tính cho từng đồi đang canh tác, trừ đồi đất rừng
    let options = farm
        .get("farm.farm-logs", "/api/farm/farm-logs/options")
        .await;
    assert_eq!(
        options["lastSprays"].as_array().unwrap().len(),
        active.len()
    );
    let board = farm
        .get("overview.dashboard", "/api/overview/dashboard")
        .await;
    assert_eq!(board["quarantines"].as_array().unwrap().len(), active.len());
}
