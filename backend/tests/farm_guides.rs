mod common;

use axum::http::{Method, StatusCode};
use chrono::{Datelike, Months, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const GUIDES: &str = "/api/farm/guides";

fn vn_day(offset: i64) -> String {
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    (today + TimeDelta::days(offset)).to_string()
}

struct Farm {
    app: TestApp,
    admin: Caller,
}

impl Farm {
    async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let admin = app.admin().await.on("farm.guides");
        Self { app, admin }
    }

    async fn guide(&self) -> Value {
        let response = self.app.get(GUIDES, &self.admin).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    }

    async fn send(&self, method: Method, uri: &str, body: Value) -> TestResponse {
        self.app
            .send(method, uri, Some(&self.admin), Some(body))
            .await
    }

    /// Đưa đồi đầu tiên vào giai đoạn, trả về mã đồi.
    async fn start(&self, stage: &str, day: i64) -> Value {
        let guide = self.guide().await;
        let hill = guide["hills"][0]["hillId"].clone();
        let input = json!({ "stageId": stage_id(&guide, stage), "startedOn": vn_day(day) });
        let uri = format!("{GUIDES}/hills/{}", hill.as_str().unwrap());
        let saved = self.send(Method::PUT, &uri, input).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT, "{}", saved.body);
        hill
    }

    async fn write_log(&self, request: u8, hill: &Value, kind: &str, note: &str, day: i64) {
        let plots = self
            .app
            .get("/api/farm/plots", &self.admin.on("farm.plots"))
            .await
            .body;
        let plots = plots.as_array().unwrap();
        let hill = plots.iter().find(|item| item["id"] == *hill).unwrap();
        let log = json!({
            "requestId": test_id(request), "kind": kind, "plotId": hill["plots"][0]["id"],
            "doneOn": vn_day(day), "quarantineDays": null, "note": note, "supplies": [],
        });
        let caller = self.admin.on("farm.farm-logs");
        let created = self
            .app
            .send(
                Method::POST,
                "/api/farm/farm-logs",
                Some(&caller),
                Some(log),
            )
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }

    async fn done_count(&self, task: &str) -> i64 {
        let guide = self.guide().await;
        let progress = guide["progress"].as_array().unwrap();
        let tasks = guide["tasks"].as_array().unwrap();
        progress
            .iter()
            .find(|item| {
                tasks
                    .iter()
                    .any(|row| row["id"] == item["taskId"] && row["name"] == task)
            })
            .unwrap()["doneCount"]
            .as_i64()
            .unwrap()
    }
}

fn stage_id(guide: &Value, name: &str) -> Value {
    let stages = guide["stages"].as_array().unwrap();
    stages.iter().find(|item| item["name"] == name).unwrap()["id"].clone()
}

#[sqlx::test]
async fn journal_entries_mark_the_matching_task_done(db: PgPool) {
    let farm = Farm::new(db).await;
    let hill = farm.start("Phục hồi sau thu hoạch", -10).await;

    // Cả giai đoạn chỉ có một việc cắt tỉa: cùng loại việc là đủ
    farm.write_log(1, &hill, "pruning", "", -3).await;
    assert_eq!(farm.done_count("Tỉa cành sau thu hoạch").await, 1);

    // Có ba việc bón phân: ghi chú phải có tên việc, không phân biệt hoa thường
    farm.write_log(2, &hill, "fertilizing", "", -2).await;
    assert_eq!(farm.done_count("Bón vôi").await, 0);
    farm.write_log(3, &hill, "fertilizing", "bón vôi buổi sáng", -1)
        .await;
    assert_eq!(farm.done_count("Bón vôi").await, 1);
    assert_eq!(farm.done_count("Bón phân hữu cơ").await, 0);

    // Làm từ trước khi vào giai đoạn thì không tính
    farm.write_log(4, &hill, "fertilizing", "Bón phân hữu cơ", -20)
        .await;
    assert_eq!(farm.done_count("Bón phân hữu cơ").await, 0);
}

#[sqlx::test]
async fn planting_month_picks_the_young_stage(db: PgPool) {
    let farm = Farm::new(db).await;
    let hill = farm.guide().await["hills"][0].clone();
    let id = hill["hillId"].clone();
    let uri = format!("/api/farm/plots/hills/{}", id.as_str().unwrap());
    let plots = farm.admin.on("farm.plots");
    // Đồi trồng được bấy nhiêu tháng thì đang ở giai đoạn nào
    let stage_at = async |months: u32| {
        let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
        let planted = today.checked_sub_months(Months::new(months)).unwrap();
        let input = json!({
            "name": hill["hillName"], "areaHa": null, "treeCount": 10, "isActive": true,
            "plantingYear": planted.year(), "plantingMonth": planted.month(),
        });
        let saved = farm
            .app
            .send(Method::PUT, &uri, Some(&plots), Some(input))
            .await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.body);
        let guide = farm.guide().await;
        let hills = guide["hills"].as_array().unwrap();
        let current = hills.iter().find(|item| item["hillId"] == id).unwrap();
        let stages = guide["stages"].as_array().unwrap();
        let stage = stages.iter().find(|item| item["id"] == current["stageId"]);
        (
            stage.map_or(Value::Null, |stage| stage["name"].clone()),
            current["isByAge"].clone(),
        )
    };

    // Đã chọn tay một giai đoạn cây con thì tuổi cây vẫn quyết định
    farm.start("Cây con năm 4", -1).await;
    for (months, name) in [
        (0, "Cây con năm 1"),
        (11, "Cây con năm 1"),
        (12, "Cây con năm 2 và 3"),
        (35, "Cây con năm 2 và 3"),
        (36, "Cây con năm 4"),
        (47, "Cây con năm 4"),
    ] {
        assert_eq!(
            stage_at(months).await,
            (json!(name), json!(true)),
            "{months}"
        );
    }
    // Qua năm thứ 4 thì không đoán
    assert_eq!(stage_at(48).await, (Value::Null, json!(false)));

    // Nhật ký từ đầu giai đoạn theo tuổi được tính là đã làm
    stage_at(13).await;
    farm.write_log(1, &id, "pruning", "", -3).await;
    assert_eq!(farm.done_count("Tỉa cành, tạo tán").await, 1);

    // Chọn giai đoạn cho trái thì theo người dùng
    farm.start("Ra hoa", -1).await;
    assert_eq!(stage_at(40).await, (json!("Ra hoa"), json!(false)));
}

#[sqlx::test]
async fn cancelled_entries_do_not_count(db: PgPool) {
    let farm = Farm::new(db).await;
    let hill = farm.start("Phục hồi sau thu hoạch", -10).await;
    farm.write_log(1, &hill, "pruning", "", 0).await;

    let caller = farm.admin.on("farm.farm-logs");
    let logs = farm.app.get("/api/farm/farm-logs", &caller).await.body;
    let uri = format!(
        "/api/farm/farm-logs/{}/cancellation",
        logs["items"][0]["id"].as_str().unwrap()
    );
    farm.app.send(Method::POST, &uri, Some(&caller), None).await;

    assert_eq!(farm.done_count("Tỉa cành sau thu hoạch").await, 0);
}

#[sqlx::test]
async fn dashboard_suggests_the_first_open_task(db: PgPool) {
    let farm = Farm::new(db).await;
    let hill = farm.start("Phục hồi sau thu hoạch", -10).await;
    let dashboard = farm.admin.on("overview.dashboard");
    let first = async || {
        let body = farm
            .app
            .get("/api/overview/dashboard", &dashboard)
            .await
            .body;
        let suggestions = body["suggestions"].as_array().unwrap().clone();
        // Đồi chưa chọn giai đoạn thì không gợi ý
        assert_eq!(suggestions.len(), 1);
        suggestions[0]["taskName"].clone()
    };

    assert_eq!(first().await, "Tỉa cành sau thu hoạch");
    farm.write_log(1, &hill, "pruning", "", 0).await;
    assert_eq!(first().await, "Bón vôi");
}

#[sqlx::test]
async fn owner_can_add_edit_and_delete_tasks(db: PgPool) {
    let farm = Farm::new(db).await;
    let stage = stage_id(&farm.guide().await, "Ra hoa");
    let task =
        json!({ "stageId": stage, "name": " Treo đèn ", "kind": "other", "note": "Buổi tối" });
    let uri = format!("{GUIDES}/tasks");

    let created = farm.send(Method::POST, &uri, task.clone()).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    assert_eq!(created.body["name"], "Treo đèn");
    let duplicate = farm.send(Method::POST, &uri, task).await;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);

    let one = format!("{uri}/{}", created.body["id"].as_str().unwrap());
    let edited = json!({ "stageId": stage, "name": "Treo đèn dẫn dụ", "kind": "other" });
    assert_eq!(
        farm.send(Method::PUT, &one, edited).await.body["name"],
        "Treo đèn dẫn dụ"
    );
    let deleted = farm
        .app
        .send(Method::DELETE, &one, Some(&farm.admin), None)
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    let missing = json!({ "stageId": stage, "name": "Khác", "kind": "other" });
    assert_eq!(
        farm.send(Method::PUT, &one, missing).await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test]
async fn rejects_wrong_input_and_missing_rights(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.guide().await;
    let uri = format!(
        "{GUIDES}/hills/{}",
        guide["hills"][0]["hillId"].as_str().unwrap()
    );
    let stage = stage_id(&guide, "Ra hoa");

    let future = json!({ "stageId": stage, "startedOn": vn_day(1) });
    let unknown = json!({ "stageId": test_id(9), "startedOn": vn_day(0) });
    for input in [future, unknown] {
        let response = farm.send(Method::PUT, &uri, input).await;
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            response.body
        );
    }

    // Chỉ được xem thì không đổi được giai đoạn
    let user = farm.app.create_user(&farm.admin, "0900000002").await;
    let rights = json!({ "farm.guides": rights(true, false, false, false) });
    farm.app
        .create_group(&farm.admin, "Thợ", &[&user], rights)
        .await;
    let viewer = farm.app.caller("0900000002").await.on("farm.guides");
    let input = json!({ "stageId": stage, "startedOn": vn_day(0) });
    let denied = farm
        .app
        .send(Method::PUT, &uri, Some(&viewer), Some(input))
        .await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}
