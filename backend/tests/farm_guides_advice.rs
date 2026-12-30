//! Hỏi AI trong Cẩm nang. Máy chủ giả thay cho Google, không gọi ra ngoài.
mod common;

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::State,
    http::{Method, StatusCode},
    routing::post,
};
use chrono::{DateTime, Datelike, TimeDelta, Utc};
use farm_erp_api::modules::{
    ai::assistant::client::GeminiClient, farm::guides::advice::service::run_weekly,
    weather::forecast::client::WeatherClient,
};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, TestResponse, rights, test_id};

const ADVICE: &str = "/api/farm/guides/advice";
const STAGE: &str = "Phục hồi sau thu hoạch";

/// Trả lời đúng `answer`, nhớ mọi câu đã hỏi.
#[derive(Clone, Default)]
struct FakeGoogle {
    answer: Arc<Mutex<Value>>,
    asked: Arc<Mutex<Vec<String>>>,
}

async fn generate(State(google): State<FakeGoogle>, Json(body): Json<Value>) -> Json<Value> {
    let text = body["contents"][0]["parts"][0]["text"].as_str().unwrap();
    google.asked.lock().unwrap().push(text.into());
    let answer = google.answer.lock().unwrap().to_string();
    Json(json!({ "candidates": [{ "content": { "parts": [{ "text": answer }] } }] }))
}

struct Farm {
    app: TestApp,
    admin: Caller,
    google: FakeGoogle,
    ai: GeminiClient,
}

impl Farm {
    async fn new(db: PgPool) -> Self {
        let google = FakeGoogle::default();
        let router = Router::new()
            .route("/v1beta/models/{call}", post(generate))
            .with_state(google.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async { axum::serve(listener, router).await });
        let client = || GeminiClient::with_url(Some("khoa-gia".into()), &url).unwrap();
        let app = TestApp::with_ai(db, client());
        let admin = app.admin().await.on("farm.guides");
        Self {
            app,
            admin,
            google,
            ai: client(),
        }
    }

    async fn send(&self, method: Method, screen: &'static str, uri: &str, body: Value) -> Value {
        let caller = self.admin.on(screen);
        let response = self.app.send(method, uri, Some(&caller), Some(body)).await;
        assert!(response.status.is_success(), "{uri}: {}", response.body);
        response.body
    }

    async fn guide(&self) -> Value {
        self.app.get("/api/farm/guides", &self.admin).await.body
    }

    /// Đưa đồi đầu tiên vào giai đoạn phục hồi, trả về Cẩm nang.
    async fn start(&self) -> Value {
        let guide = self.guide().await;
        let uri = format!(
            "/api/farm/guides/hills/{}",
            guide["hills"][0]["hillId"].as_str().unwrap()
        );
        let input = json!({ "stageId": stage_id(&guide, STAGE), "startedOn": vn_day(-30) });
        self.send(Method::PUT, "farm.guides", &uri, input).await;
        self.guide().await
    }

    async fn ask(&self, answer: Value) -> TestResponse {
        *self.google.answer.lock().unwrap() = answer;
        let body = json!({ "question": " Tuần này nên làm gì? " });
        self.app
            .send(Method::POST, ADVICE, Some(&self.admin), Some(body))
            .await
    }

    /// Câu trả lời cho đồi đầu tiên.
    async fn first(&self, hill: Value) -> Value {
        let mut hill = hill;
        hill["hill"] = json!(0);
        let response = self.ask(json!({ "hills": [hill] })).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body["hills"][0].clone()
    }

    fn questions(&self) -> Vec<String> {
        self.google.asked.lock().unwrap().clone()
    }

    async fn run_weekly(&self, now: DateTime<Utc>) -> bool {
        let weather = WeatherClient::new(None, None).unwrap();
        run_weekly(&self.app.db, &self.ai, &weather, now)
            .await
            .unwrap()
    }
}

fn vn_day(offset: i64) -> String {
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    (today + TimeDelta::days(offset)).to_string()
}

fn stage_id(guide: &Value, name: &str) -> Value {
    let stages = guide["stages"].as_array().unwrap();
    stages.iter().find(|stage| stage["name"] == name).unwrap()["id"].clone()
}

/// Số thứ tự trong Cẩm nang và nội dung của việc đầu tiên thuộc giai đoạn này.
fn first_task(guide: &Value, stage: &str) -> (usize, Value) {
    let stage = stage_id(guide, stage);
    let tasks = guide["tasks"].as_array().unwrap();
    let index = tasks.iter().position(|task| task["stageId"] == stage);
    (index.unwrap(), tasks[index.unwrap()].clone())
}

#[sqlx::test]
async fn one_question_answers_every_hill_and_the_server_decides_the_source(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.start().await;
    let (index, task) = first_task(&guide, STAGE);
    let (other_index, _) = first_task(&guide, "Cây con năm 1");

    // Việc có thật trong giai đoạn: tên và loại việc lấy theo Cẩm nang, không theo lời AI
    let hill = farm
        .first(json!({
            "needed": true, "guideTask": index, "taskName": "Tên khác", "taskKind": "other",
            "why": "Chưa có ghi chép.", "startDate": vn_day(1), "endDate": vn_day(2),
        }))
        .await;
    assert_eq!(hill["state"], "todo");
    assert_eq!(hill["source"], "guide");
    assert_eq!(hill["taskName"], task["name"]);
    assert_eq!(hill["taskKind"], task["kind"]);
    assert_eq!(hill["startDate"], vn_day(1));
    assert_eq!(hill["endDate"], vn_day(2));
    assert!(hill["plotId"].is_string());

    // AI nhận là theo Cẩm nang nhưng việc thuộc giai đoạn khác, ngày đã qua
    let hill = farm
        .first(json!({
            "needed": true, "guideTask": other_index, "taskName": "Kiểm tra rãnh thoát nước",
            "taskKind": "other", "why": "Sắp mưa.", "startDate": vn_day(-1),
        }))
        .await;
    assert_eq!(hill["source"], "ai");
    assert_eq!(hill["taskName"], "Kiểm tra rãnh thoát nước");
    assert_eq!(hill["startDate"], Value::Null);

    // Không cần làm gì. Đồi còn lại chưa chọn giai đoạn thì chỉ nhắc chọn
    let answer = json!({ "hills": [
        { "hill": 0, "needed": false, "why": "Vừa làm xong." },
        { "hill": 1, "needed": true, "taskName": "Tưới", "why": "Trời khô." },
    ] });
    let advice = farm.ask(answer).await.body;
    assert_eq!(advice["hills"][0]["state"], "nothing");
    assert_eq!(advice["hills"][0]["source"], Value::Null);
    assert_eq!(advice["hills"][1]["state"], "no_stage");
    assert_eq!(advice["hills"][1]["taskName"], "");
    assert_eq!(
        advice["hills"].as_array().unwrap().len(),
        guide["hills"].as_array().unwrap().len()
    );
    assert_eq!(advice["question"], "Tuần này nên làm gì?");
    assert_eq!(advice["logUntil"], Value::Null);
    assert_eq!(advice["forecastUntil"], Value::Null);
    // Mỗi câu hỏi gọi AI đúng một lần
    assert_eq!(farm.questions().len(), 3);
}

#[sqlx::test]
async fn medicine_names_and_doses_never_reach_the_screen(db: PgPool) {
    let farm = Farm::new(db).await;
    farm.start().await;
    let supply = json!({
        "name": "Siêu Rầy 25EC", "category": "pesticide", "unit": "chai", "minQuantity": null,
        "quarantineDays": 7, "isActive": true,
    });
    farm.send(
        Method::POST,
        "warehouse.stock",
        "/api/warehouse/stock/supplies",
        supply,
    )
    .await;

    for why in [
        "Phun siêu rầy 25ec sáng sớm.",
        "Phun abamectin.",
        "Bón 2 kg mỗi gốc.",
        "Pha 20ml một bình.",
    ] {
        let hill = json!({ "needed": true, "taskName": "Phun rầy", "why": why });
        let hill = farm.first(hill).await;
        assert_eq!(hill["state"], "unusable", "{why}");
        assert_eq!(hill["why"], "", "{why}");
    }
    let hill = json!({ "needed": true, "taskName": "Phun Siêu Rầy 25EC", "why": "Có rầy." });
    assert_eq!(farm.first(hill).await["state"], "unusable");
    let intro = farm
        .ask(json!({ "intro": "Pha 5 lít.", "hills": [] }))
        .await;
    assert_eq!(intro.body["intro"], "");
    // AI không trả lời cho đồi này
    assert_eq!(intro.body["hills"][0]["state"], "unusable");
}

#[sqlx::test]
async fn sends_farm_facts_but_no_names_notes_or_money(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.start().await;
    let (_, task) = first_task(&guide, STAGE);
    let hill = guide["hills"][0]["hillName"].as_str().unwrap();
    let options = farm
        .app
        .get(
            "/api/farm/farm-logs/options",
            &farm.admin.on("farm.farm-logs"),
        )
        .await
        .body;
    let plots = options["plots"].as_array().unwrap();
    let plot = plots.iter().find(|plot| plot["hillName"] == hill).unwrap()["id"].clone();

    let supply = json!({
        "name": "Siêu Rầy 25EC", "category": "pesticide", "unit": "chai", "minQuantity": null,
        "quarantineDays": 7, "isActive": true,
    });
    farm.send(
        Method::POST,
        "warehouse.stock",
        "/api/warehouse/stock/supplies",
        supply,
    )
    .await;
    let log = json!({
        "requestId": test_id(1), "kind": "watering", "plotId": plot, "doneOn": vn_day(-2),
        "quarantineDays": null, "note": "Bác Bảy tưới giúp", "supplies": [],
    });
    farm.send(Method::POST, "farm.farm-logs", "/api/farm/farm-logs", log)
        .await;
    let incident = json!({
        "requestId": test_id(2), "description": "Bác Bảy làm vỡ ống", "plotId": plot,
    });
    farm.send(
        Method::POST,
        "incidents.reports",
        "/api/incidents/reports",
        incident,
    )
    .await;
    let work = json!({
        "workers": [{ "requestId": test_id(3), "workerName": "Bảy", "amount": "987654" }],
        "taskName": task["name"], "taskKind": task["kind"], "plotId": plot,
        "startDate": vn_day(0), "endDate": vn_day(1), "note": "Gọi Bảy trước",
    });
    farm.send(
        Method::POST,
        "labor.attendance",
        "/api/labor/attendance",
        work,
    )
    .await;

    // Việc AI chọn đang có người làm thì không cho giao nữa
    let name = task["name"].as_str().unwrap();
    let hill_advice = json!({ "hill": 0, "needed": true, "taskName": name, "why": "Tới lúc." });
    let advice = farm.ask(json!({ "hills": [hill_advice] })).await.body;
    assert_eq!(advice["hills"][0]["state"], "assigned");
    assert_eq!(advice["logUntil"], vn_day(-2));

    let asked = farm.questions().pop().unwrap();
    for part in [
        STAGE,
        "tưới",
        "Việc đã giao, chưa xong",
        "Sự cố chưa xử lý",
        "còn 0 chai",
        "Dự báo thời tiết: không có",
        "Tuần này nên làm gì?",
    ] {
        assert!(asked.contains(part), "thiếu {part}: {asked}");
    }
    for part in ["Bảy", "987654", "Siêu Rầy", "10.5", "106.25"] {
        assert!(!asked.contains(part), "lộ {part}: {asked}");
    }
}

#[sqlx::test]
async fn weekly_advice_is_written_once_on_monday_morning(db: PgPool) {
    let farm = Farm::new(db).await;
    // Thứ Hai tuần này, 5 giờ sáng ở Việt Nam là 22 giờ Chủ Nhật giờ UTC
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    let monday = today - TimeDelta::days(today.weekday().num_days_from_monday().into());
    let five = monday.and_hms_opt(5, 0, 0).unwrap().and_utc() - TimeDelta::hours(7);

    // Chưa đồi nào chọn giai đoạn thì không gọi AI
    assert!(!farm.run_weekly(five).await);
    let guide = farm.start().await;
    let (index, _) = first_task(&guide, STAGE);
    let hill = json!({ "hill": 0, "needed": true, "guideTask": index, "why": "Tới lúc." });
    *farm.google.answer.lock().unwrap() = json!({ "hills": [hill] });
    assert!(!farm.run_weekly(five - TimeDelta::minutes(1)).await);
    assert!(!farm.run_weekly(five + TimeDelta::days(1)).await);
    assert!(farm.questions().is_empty());

    assert!(farm.run_weekly(five).await);
    assert!(!farm.run_weekly(five + TimeDelta::hours(1)).await);
    assert_eq!(farm.questions().len(), 1);

    // Màn Cẩm nang mở lại được, Tổng quan báo ở nút chuông
    let options = farm.app.get(ADVICE, &farm.admin).await.body;
    assert_eq!(options["isEnabled"], true);
    assert_eq!(options["weekly"]["hills"][0]["state"], "todo");
    let caller = farm.admin.on("overview.dashboard");
    let dashboard = farm.app.get("/api/overview/dashboard", &caller).await.body;
    assert_eq!(dashboard["weeklyAdviceCount"], 1);
}

#[sqlx::test]
async fn asking_needs_a_question_a_stage_a_key_and_permission(db: PgPool) {
    let farm = Farm::new(db.clone()).await;
    // Chưa đồi nào chọn giai đoạn
    let response = farm.ask(json!({ "hills": [] })).await;
    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    farm.start().await;
    for question in [String::from("  "), "a".repeat(301)] {
        let body = json!({ "question": question });
        let response = farm
            .app
            .send(Method::POST, ADVICE, Some(&farm.admin), Some(body))
            .await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    assert!(farm.questions().is_empty());

    // Người không có quyền Cẩm nang
    let user = farm.app.create_user(&farm.admin, "0900000002").await;
    let permissions = json!({ "farm.plots": rights(true, false, false, false) });
    farm.app
        .create_group(&farm.admin, "Chỉ xem đồi", &[&user], permissions)
        .await;
    let caller = farm.app.caller("0900000002").await.on("farm.guides");
    assert_eq!(
        farm.app.get(ADVICE, &caller).await.status,
        StatusCode::FORBIDDEN
    );
    let body = json!({ "question": "Làm gì?" });
    let response = farm
        .app
        .send(Method::POST, ADVICE, Some(&caller), Some(body.clone()))
        .await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);

    // Chưa có khóa: Cẩm nang vẫn mở được, hỏi thì báo rõ
    let app = TestApp::new(db);
    let options = app.get(ADVICE, &farm.admin).await.body;
    assert_eq!(options, json!({ "isEnabled": false, "weekly": null }));
    let response = app
        .send(Method::POST, ADVICE, Some(&farm.admin), Some(body))
        .await;
    assert_eq!(response.status, StatusCode::SERVICE_UNAVAILABLE);
}

/// Ghi thẳng vào database: nhật ký, và vật tư đã dùng nếu có.
async fn add_log(db: &PgPool, hill: Option<&str>, kind: &str, days_ago: i32, supply: Option<&str>) {
    sqlx::query(
        "WITH l AS (
             INSERT INTO farm_logs (request_id, kind, plot_id, done_on, note, created_by)
             SELECT gen_random_uuid(), $2,
                    (SELECT p.id FROM plots p JOIN hills h ON h.id = p.hill_id WHERE h.name = $1),
                    (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date - $3, 'Bác Bảy làm', id
             FROM users LIMIT 1
             RETURNING id, done_on, created_by
         )
         INSERT INTO stock_movements (supply_id, kind, quantity, moved_on, farm_log_id, created_by)
         SELECT s.id, 'issue', 1, l.done_on, l.id, l.created_by
         FROM l JOIN supplies s ON s.name = $4",
    )
    .bind(hill)
    .bind(kind)
    .bind(days_ago)
    .bind(supply)
    .execute(db)
    .await
    .unwrap();
}

/// Phần chữ của một đồi trong câu gửi AI.
fn hill_part(asked: &str, number: usize) -> String {
    let start = asked.find(&format!("Đồi số {number}:")).unwrap();
    asked[start..].split("\n\n").next().unwrap().into()
}

#[sqlx::test]
async fn reads_twelve_months_of_the_journal_without_names(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.start().await;
    let hill = |number: usize| {
        guide["hills"][number]["hillName"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let db = &farm.app.db;
    sqlx::query(
        "INSERT INTO supplies (name, category, unit, quantity, moa_groups, pests)
         VALUES ('NPK 20-20-15', 'fertilizer', 'bao', 9, '{}', '{}'),
                ('Siêu Rầy 25EC', 'pesticide', 'chai', 9, '{IRAC 4A}', '{planthopper}'),
                ('Trị Nấm X', 'pesticide', 'chai', 9, '{}', '{}')",
    )
    .execute(db)
    .await
    .unwrap();
    // Đồi 0: bón phân 200 ngày trước, sau đó 60 lần tưới. Hơn 50 dòng vẫn phải thấy lần bón
    add_log(db, Some(&hill(0)), "fertilizing", 200, Some("NPK 20-20-15")).await;
    for day in 1..=60 {
        add_log(db, Some(&hill(0)), "watering", day, None).await;
    }
    add_log(db, Some(&hill(0)), "spraying", 70, Some("Siêu Rầy 25EC")).await;
    add_log(db, Some(&hill(1)), "spraying", 70, Some("Siêu Rầy 25EC")).await;
    add_log(db, Some(&hill(1)), "spraying", 80, Some("Trị Nấm X")).await;
    // Cũ hơn 12 tháng: chỉ còn ở lần cuối
    add_log(db, Some(&hill(1)), "pruning", 500, None).await;
    // Mới hơn nhưng đã hủy
    add_log(db, Some(&hill(0)), "fertilizing", 3, None).await;
    sqlx::query(
        "UPDATE farm_logs SET cancelled_at = now(), cancelled_by = created_by
         WHERE kind = 'fertilizing' AND done_on > CURRENT_DATE - 10",
    )
    .execute(db)
    .await
    .unwrap();

    farm.ask(json!({ "hills": [] })).await;
    let asked = farm.questions().pop().unwrap();
    let (first, second) = (hill_part(&asked, 0), hill_part(&asked, 1));
    assert!(
        first.contains(&format!("bón phân {}", vn_day(-200))),
        "{first}"
    );
    assert!(
        !asked.contains(&format!("{}: bón phân", vn_day(-3))),
        "{asked}"
    );
    assert!(
        second.contains(&format!("cắt tỉa {}", vn_day(-500))),
        "{second}"
    );
    assert!(second.contains("Nhật ký chưa ghi: bón phân"), "{second}");
    assert!(
        !asked.contains(&format!("{}: cắt tỉa", vn_day(-500))),
        "{asked}"
    );
    assert!(asked.contains(&format!("{}: bón phân (phân NPK 20-20-15)", vn_day(-200))));
    assert!(
        asked.contains("(thuốc trị chưa rõ trị gì, chưa rõ nhóm)"),
        "{asked}"
    );
    // Hai đồi phun cùng ngày, cùng nhóm thì gom một dòng
    let sprayed = format!("{}: phun thuốc (thuốc trị rầy, IRAC 4A), ", vn_day(-70));
    let row = asked.lines().find(|row| row.contains(&sprayed)).unwrap();
    assert!(row.contains(&hill(0)) && row.contains(&hill(1)), "{row}");
    assert!(first.contains("Số cây: "), "{first}");
    for part in ["Bảy", "Siêu Rầy", "Trị Nấm"] {
        assert!(!asked.contains(part), "lộ {part}: {asked}");
    }

    // Việc của tất cả các đồi tính cho từng đồi
    add_log(db, None, "mowing", 5, None).await;
    farm.ask(json!({ "hills": [] })).await;
    let asked = farm.questions().pop().unwrap();
    for number in 0..2 {
        assert!(hill_part(&asked, number).contains(&format!("cắt cỏ {}", vn_day(-5))));
    }
}

#[sqlx::test]
async fn a_question_about_the_past_is_only_answered(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.start().await;
    let hill = guide["hills"][1]["hillName"].as_str().unwrap();
    add_log(&farm.app.db, Some(hill), "fertilizing", 20, None).await;
    let day = |offset| {
        let day = vn_day(offset);
        format!("{}/{}/{}", &day[8..], &day[5..7], &day[..4])
    };

    // Chỉ hiện đồi được hỏi, kể cả đồi chưa chọn giai đoạn. AI đòi giao việc cũng bỏ
    let answer = |why: String| {
        json!({ "asksHistory": true, "hills": [
            { "hill": 1, "needed": true, "taskName": "Bón phân", "why": why },
        ] })
    };
    let advice = farm
        .ask(answer(format!("Bón phân ngày {}.", day(-20))))
        .await
        .body;
    assert_eq!(advice["hills"].as_array().unwrap().len(), 1);
    assert_eq!(advice["hills"][0]["state"], "answered");
    assert_eq!(advice["hills"][0]["taskName"], "");
    assert_eq!(advice["logUntil"], vn_day(-20));
    assert_eq!(advice["isLogHidden"], false);

    // Ngày không có trong dữ liệu là AI đoán, app bỏ
    let advice = farm
        .ask(answer(format!("Bón phân ngày {}.", day(-21))))
        .await
        .body;
    assert_eq!(advice["hills"][0]["state"], "unusable");
    assert_eq!(advice["hills"][0]["why"], "");
    let nothing = farm.ask(json!({ "asksHistory": true, "hills": [] })).await;
    assert_eq!(nothing.status, StatusCode::SERVICE_UNAVAILABLE);
}

#[sqlx::test]
async fn the_journal_is_left_out_for_people_who_cannot_read_it(db: PgPool) {
    let farm = Farm::new(db).await;
    let guide = farm.start().await;
    let hill = guide["hills"][0]["hillName"].as_str().unwrap();
    add_log(&farm.app.db, Some(hill), "watering", 20, None).await;
    let user = farm.app.create_user(&farm.admin, "0900000003").await;
    let permissions = json!({ "farm.guides": rights(true, false, false, false) });
    farm.app
        .create_group(&farm.admin, "Chỉ xem Cẩm nang", &[&user], permissions)
        .await;
    let caller = farm.app.caller("0900000003").await.on("farm.guides");
    *farm.google.answer.lock().unwrap() = json!({ "hills": [] });
    let body = json!({ "question": "Tưới lần cuối khi nào?" });
    let response = farm
        .app
        .send(Method::POST, ADVICE, Some(&caller), Some(body))
        .await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    assert_eq!(response.body["isLogHidden"], true);
    assert_eq!(response.body["logUntil"], Value::Null);
    let asked = farm.questions().pop().unwrap();
    assert!(asked.contains("chưa được xem Nhật ký"), "{asked}");
    for part in [vn_day(-20).as_str(), "Lần cuối", "Số cây", "còn trong kho"] {
        assert!(!asked.contains(part), "lộ {part}: {asked}");
    }
}
