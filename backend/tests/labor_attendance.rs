mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Labor, TestResponse, rights, test_id};

const DAY_14: &str = "2026-12-14";
const DAY_15: &str = "2026-12-15";
const DAY_16: &str = "2026-12-16";
const DAY_17: &str = "2026-12-17";
// 6 giờ 42 sáng ngày 14 giờ Việt Nam
const MORNING: &str = "2026-12-13T23:42:00Z";
const NOON: &str = "2026-12-14T04:30:00Z";
const AFTERNOON: &str = "2026-12-14T06:00:00Z";
const EVENING: &str = "2026-12-14T10:00:00Z";

async fn check_in(labor: &Labor, number: u8, work_id: &str, at: &str) -> TestResponse {
    let body = json!({ "id": test_id(number), "workOrderId": work_id, "checkInAt": at });
    labor.send(Method::POST, "/entries", body).await
}

async fn check_out(labor: &Labor, numbers: &[u8], at: &str) -> TestResponse {
    let ids: Vec<_> = numbers.iter().copied().map(test_id).collect();
    let body = json!({ "ids": ids, "checkOutAt": at });
    labor.send(Method::PUT, "/entries/check-out", body).await
}

fn vn_day(offset: i64) -> String {
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    (today + TimeDelta::days(offset)).to_string()
}

#[sqlx::test]
async fn people_stay_on_the_list_until_the_end_date(db: PgPool) {
    let labor = Labor::new(db).await;
    labor
        .add(1, &["Tuấn", " An  Bến Tre ", "Cường"], DAY_14, DAY_16)
        .await;
    labor.add(4, &["Bình"], DAY_14, DAY_14).await;

    // Nhập một lần ngày 14, ngày 15 và 16 tự có. Ngày 17 hết hạn thì không
    assert_eq!(
        labor.names(DAY_14).await,
        ["An Bến Tre", "Bình", "Cường", "Tuấn"]
    );
    for day in [DAY_15, DAY_16] {
        assert_eq!(labor.names(day).await, ["An Bến Tre", "Cường", "Tuấn"]);
    }
    assert!(labor.names(DAY_17).await.is_empty());
    assert!(labor.names("2026-12-13").await.is_empty());

    // Mỗi dòng đủ: làm gì, ở đâu, từ ngày tới ngày
    let item = &labor.day(DAY_15).await[2];
    assert_eq!(item["taskName"], "Cắt cỏ");
    assert_eq!(item["hillName"], "Đồi 1");
    assert_eq!(item["plotName"], "Lô 1");
    assert_eq!(item["startDate"], DAY_14);
    assert_eq!(item["endDate"], DAY_16);
    assert_eq!(item["status"], "in_progress");
    assert_eq!(item["entries"], json!([]));
}

#[sqlx::test]
async fn finished_work_leaves_the_list_and_late_work_stays_today(db: PgPool) {
    let labor = Labor::new(db).await;
    // Xong sớm hôm nay thì hôm nay còn thấy, mai không nhảy qua nữa
    labor.add(1, &["Tuấn"], &vn_day(0), &vn_day(2)).await;
    let work_id = labor.work_id(&vn_day(0), "Tuấn").await;
    let done = |is_done: bool| json!({ "isDone": is_done });
    let path = format!("/{work_id}/done");
    let response = labor.send(Method::PUT, &path, done(true)).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT, "{}", response.body);
    assert_eq!(labor.names(&vn_day(0)).await, ["Tuấn"]);
    assert!(labor.names(&vn_day(1)).await.is_empty());

    // Bấm nhầm thì mở lại được
    labor.send(Method::PUT, &path, done(false)).await;
    assert_eq!(labor.names(&vn_day(1)).await, ["Tuấn"]);

    // Trễ hạn chưa xong: vẫn hiện hôm nay để điểm danh tiếp, có báo trễ
    labor.add(2, &["An"], &vn_day(-3), &vn_day(-1)).await;
    let today = labor.day(&vn_day(0)).await;
    let late: Vec<_> = today.iter().map(|item| &item["isLate"]).collect();
    assert_eq!(late, [&json!(true), &json!(false)]);
    assert_eq!(labor.names(&vn_day(1)).await, ["Tuấn"]);
}

#[sqlx::test]
async fn resending_the_list_does_not_add_people_twice(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn", "An"], DAY_14, DAY_16).await;
    labor.add(1, &["Tuấn", "An"], DAY_14, DAY_16).await;
    assert_eq!(labor.names(DAY_14).await.len(), 2);

    // Gửi lại nhưng đã sửa ngày: phải báo, không được im lặng bỏ ngày mới
    let changed = labor.task(1, &["Tuấn", "An"], DAY_14, DAY_15);
    let conflict = labor.send(Method::POST, "", changed).await;
    assert_eq!(conflict.status, StatusCode::CONFLICT);

    // Gõ tên hoa hay thường vẫn là một thợ
    labor.add(3, &["TUẤN"], DAY_17, DAY_17).await;
    let workers = labor
        .app
        .get("/api/labor/attendance/workers", &labor.admin)
        .await;
    assert_eq!(workers.body.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn one_wrong_person_cancels_the_whole_save(db: PgPool) {
    let labor = Labor::new(db).await;
    let twice = labor.task(1, &["Tuấn", "tuấn"], DAY_14, DAY_16);
    let blank = labor.task(1, &["Tuấn", "  "], DAY_14, DAY_16);
    let nobody = labor.task(1, &[], DAY_14, DAY_16);
    let backwards = labor.task(1, &["Tuấn"], DAY_16, DAY_14);
    let mut no_plot = labor.task(1, &["Tuấn"], DAY_14, DAY_16);
    no_plot["plotId"] = json!(test_id(99));
    let mut no_task = labor.task(1, &["Tuấn"], DAY_14, DAY_16);
    no_task["taskName"] = json!(" ");

    for body in [twice, blank, nobody, backwards, no_plot, no_task] {
        let response = labor.send(Method::POST, "", body).await;
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            response.body
        );
    }
    assert!(labor.names(DAY_14).await.is_empty());
}

#[sqlx::test]
async fn worker_can_leave_and_come_back_in_a_day(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn"], DAY_14, DAY_16).await;
    let work_id = labor.work_id(DAY_14, "Tuấn").await;

    let first = check_in(&labor, 11, &work_id, MORNING).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    assert_eq!(first.body["workDate"], DAY_14);
    assert_eq!(first.body["checkInAt"], MORNING);
    assert_eq!(first.body["isTimeEdited"], false);

    // Chưa về thì không điểm danh vào thêm lần nữa
    let twice = check_in(&labor, 12, &work_id, NOON).await;
    assert_eq!(twice.status, StatusCode::CONFLICT);

    let left = check_out(&labor, &[11], NOON).await;
    assert_eq!(left.body[0]["checkOutAt"], NOON, "{}", left.body);
    let back = check_in(&labor, 12, &work_id, AFTERNOON).await;
    assert_eq!(back.status, StatusCode::CREATED, "{}", back.body);

    let entries = labor.day(DAY_14).await[0]["entries"].clone();
    assert_eq!(entries.as_array().unwrap().len(), 2);
    assert_eq!(entries[1]["checkOutAt"], Value::Null);
    // Giờ của ngày nào nằm ở ngày đó
    assert_eq!(labor.day(DAY_15).await[0]["entries"], json!([]));

    // Đã có điểm danh thì không xóa người khỏi danh sách được
    let path = format!("/{work_id}");
    let deleted = labor.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(deleted.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn resending_keeps_the_first_times(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["An", "Bình", "Cường"], DAY_14, DAY_14).await;
    for (number, name) in [(11, "An"), (12, "Bình"), (13, "Cường")] {
        let work_id = labor.work_id(DAY_14, name).await;
        check_in(&labor, number, &work_id, MORNING).await;
    }

    // Tất cả về: ai về trước rồi thì giữ giờ cũ
    check_out(&labor, &[12], NOON).await;
    let all = check_out(&labor, &[11, 12, 13], EVENING).await;
    let entries = all.body.as_array().unwrap();
    let times: Vec<_> = entries.iter().map(|entry| &entry["checkOutAt"]).collect();
    assert_eq!(times, [EVENING, NOON, EVENING]);

    // Gửi lại lượt vào sau khi đã về cũng không mở lại
    let work_id = labor.work_id(DAY_14, "Bình").await;
    let again = check_in(&labor, 12, &work_id, MORNING).await;
    assert_eq!(again.status, StatusCode::CREATED, "{}", again.body);
    assert_eq!(again.body["checkOutAt"], NOON);
}

#[sqlx::test]
async fn edited_time_is_marked_and_audited(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn"], DAY_14, DAY_16).await;
    let work_id = labor.work_id(DAY_14, "Tuấn").await;
    check_in(&labor, 11, &work_id, MORNING).await;
    let path = format!("/entries/{}", test_id(11));
    let edit = |check_in: &str, check_out: Value| json!({ "checkInAt": check_in, "checkOutAt": check_out });

    // Sai thì báo: về trước khi vào, dời sang ngày khác, giờ chưa tới
    for body in [
        edit(NOON, json!(MORNING)),
        edit("2026-12-12T23:42:00Z", Value::Null),
        edit(MORNING, json!("2999-01-01T00:00:00Z")),
    ] {
        let response = labor.send(Method::PUT, &path, body).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let body = edit(MORNING, json!(EVENING));
    let edited = labor.send(Method::PUT, &path, body).await;
    assert_eq!(edited.body["isTimeEdited"], true, "{}", edited.body);
    let deleted = labor.send(Method::DELETE, &path, Value::Null).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    let logs: Vec<(String, Option<Value>)> = sqlx::query_as(
        "SELECT action, before_data FROM audit_logs WHERE entity = 'attendances' ORDER BY id",
    )
    .fetch_all(&labor.app.db)
    .await
    .unwrap();
    let actions: Vec<_> = logs.iter().map(|log| log.0.as_str()).collect();
    assert_eq!(actions, ["create", "update", "delete"]);
    assert_eq!(logs[1].1.as_ref().unwrap()["checkOutAt"], Value::Null);

    // Quên điểm danh thì ghi bù được, có đánh dấu nhập tay
    let body = json!({
        "id": test_id(12), "workOrderId": work_id,
        "checkInAt": MORNING, "checkOutAt": EVENING, "isManual": true,
    });
    let added = labor.send(Method::POST, "/entries", body).await;
    assert_eq!(added.body["isTimeEdited"], true, "{}", added.body);
}

#[sqlx::test]
async fn hidden_worker_comes_back_when_typed_again(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn", "An"], DAY_14, DAY_14).await;
    let get = async |path: &str| {
        let uri = format!("/api/labor/attendance{path}");
        labor.app.get(&uri, &labor.admin).await.body
    };
    let workers = get("/workers").await;
    let path = format!("/workers/{}", workers[1]["id"].as_str().unwrap());

    let taken = json!({ "name": "an", "isActive": true });
    let conflict = labor.send(Method::PUT, &path, taken).await;
    assert_eq!(conflict.status, StatusCode::CONFLICT);
    let hidden = json!({ "name": "Tuấn", "isActive": false });
    let response = labor.send(Method::PUT, &path, hidden).await;
    assert_eq!(response.status, StatusCode::OK);

    // Không còn trong danh sách để chọn, nhưng ngày đã làm vẫn thấy
    let options = get("/options").await;
    assert_eq!(options["workers"].as_array().unwrap().len(), 1);
    assert_eq!(options["workers"][0]["currentTask"], "Cắt cỏ");
    assert_eq!(
        options["tasks"],
        json!([{ "name": "Cắt cỏ", "kind": "mowing" }])
    );
    // Bản đồ vườn dựa vào mã đồi để mở sẵn đúng lô
    assert!(options["plots"][0]["hillId"].is_string());
    assert_eq!(labor.names(DAY_14).await.len(), 2);

    labor.add(3, &["tuấn"], DAY_15, DAY_15).await;
    assert_eq!(get("/workers").await[1]["isActive"], true);
}

#[sqlx::test]
async fn leader_never_sees_the_money(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn"], DAY_14, DAY_16).await;
    let work_id = labor.work_id(DAY_14, "Tuấn").await;
    let pricing = json!({ "pricingMethod": "lump_sum", "amount": "7654321" });
    let uri = format!("/api/labor/work-orders/{work_id}/pricing");
    let director = labor.admin.on("labor.work-orders");
    let priced = labor
        .app
        .send(Method::PUT, &uri, Some(&director), Some(pricing))
        .await;
    assert_eq!(priced.status, StatusCode::NO_CONTENT, "{}", priced.body);

    let leader_id = labor.app.create_user(&labor.admin, "0911111111").await;
    let rights = json!({ "labor.attendance": rights(true, true, true, true) });
    labor
        .app
        .create_group(&labor.admin, "Tổ trưởng", &[&leader_id], rights)
        .await;
    let leader = labor.app.caller("0911111111").await.on("labor.attendance");

    // Không API nào của tổ trưởng trả về tiền
    for path in [
        format!("?date={DAY_14}"),
        "/options".into(),
        format!("/{work_id}"),
        "/workers".into(),
    ] {
        let uri = format!("/api/labor/attendance{path}");
        let response = labor.app.get(&uri, &leader).await;
        assert_eq!(response.status, StatusCode::OK, "{uri}");
        let text = response.body.to_string().to_lowercase();
        for word in ["7654321", "amount", "price", "pricing", "deduction"] {
            assert!(!text.contains(word), "{uri}: {text}");
        }
    }

    // Không mở được tiền khoán, kể cả khi tự sửa x-screen-code
    for screen in ["labor.work-orders", "labor.attendance"] {
        let caller = leader.on(screen);
        let response = labor.app.get("/api/labor/work-orders", &caller).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    // Việc đã trễ hạn thì tổ trưởng sửa được tên việc, không dời được hạn. Giám đốc dời được
    let uri = format!("/api/labor/attendance/{work_id}");
    let edit = |task: &str, end: &str| {
        json!({
            "taskName": task, "taskKind": "mowing", "plotId": labor.plot_id, "startDate": DAY_14, "endDate": end,
        })
    };
    for (caller, end, status) in [
        (&leader, DAY_16, StatusCode::NO_CONTENT),
        (&leader, "2099-12-31", StatusCode::UNPROCESSABLE_ENTITY),
        (&labor.admin, DAY_17, StatusCode::NO_CONTENT),
    ] {
        // Lùi giờ xong để việc luôn bị trễ, không phụ thuộc ngày chạy test
        sqlx::query("UPDATE work_orders SET status = 'done', done_at = '2027-01-01T00:00:00Z'")
            .execute(&labor.app.db)
            .await
            .unwrap();
        let body = Some(edit("Phát cỏ", end));
        let response = labor.app.send(Method::PUT, &uri, Some(caller), body).await;
        assert_eq!(response.status, status, "{end}: {}", response.body);
    }
}

#[sqlx::test]
async fn each_action_needs_its_own_right(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn"], DAY_14, DAY_16).await;
    let work_id = labor.work_id(DAY_14, "Tuấn").await;
    check_in(&labor, 11, &work_id, MORNING).await;
    let viewer_id = labor.app.create_user(&labor.admin, "0911111111").await;
    let rights = json!({ "labor.attendance": rights(true, false, false, false) });
    labor
        .app
        .create_group(&labor.admin, "Chỉ xem", &[&viewer_id], rights)
        .await;
    let viewer = labor.app.caller("0911111111").await.on("labor.attendance");

    let entry = format!("/entries/{}", test_id(11));
    let task = labor.task(2, &["An"], DAY_14, DAY_14);
    let time = json!({ "checkInAt": NOON });
    let tick = json!({ "id": test_id(12), "workOrderId": work_id, "checkInAt": NOON });
    let leave = json!({ "ids": [test_id(11)], "checkOutAt": NOON });
    let worker = json!({ "name": "B", "isActive": true });
    for (method, path, body) in [
        (Method::POST, String::new(), task.clone()),
        (Method::PUT, format!("/{work_id}"), task),
        (Method::DELETE, format!("/{work_id}"), Value::Null),
        (
            Method::PUT,
            format!("/{work_id}/done"),
            json!({ "isDone": true }),
        ),
        (Method::POST, "/entries".into(), tick),
        (Method::PUT, "/entries/check-out".into(), leave),
        (Method::PUT, entry.clone(), time),
        (Method::DELETE, entry, Value::Null),
        (Method::PUT, format!("/workers/{}", test_id(1)), worker),
    ] {
        let uri = format!("/api/labor/attendance{path}");
        let response = labor
            .app
            .send(method, &uri, Some(&viewer), Some(body))
            .await;
        assert_eq!(response.status, StatusCode::FORBIDDEN, "{uri}");
    }
}

#[sqlx::test]
async fn each_person_gets_their_own_amount_when_added(db: PgPool) {
    let labor = Labor::new(db).await;
    let mut body = labor.task(1, &["Tuấn", "An", "Cường"], DAY_14, DAY_16);
    body["workers"][0]["amount"] = json!("500000");
    body["workers"][1]["amount"] = json!("300000");
    let amounts = || async {
        let caller = labor.admin.on("labor.work-orders");
        let orders = labor.app.get("/api/labor/work-orders", &caller).await.body;
        let mut amounts: Vec<_> = orders["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|order| {
                let name = order["workerName"].as_str().unwrap().to_string();
                (name, order["amount"].as_str().map(str::to_string))
            })
            .collect();
        amounts.sort();
        amounts
    };

    // Mất sóng gửi lại thì không ghi thêm. Người chưa chốt giá thì trống
    for _ in 0..2 {
        let saved = labor.send(Method::POST, "", body.clone()).await;
        assert_eq!(saved.status, StatusCode::CREATED, "{}", saved.body);
    }
    let saved = amounts().await;
    let amount_of = |index: usize| saved[index].1.as_deref().and_then(|text| text.parse().ok());
    assert_eq!(saved.len(), 3);
    assert_eq!(
        [amount_of(0), amount_of(1), amount_of(2)],
        [Some(300_000.0), None, Some(500_000.0)]
    );

    // Gửi lại với số tiền khác thì báo, số tiền sai thì không lưu ai
    body["workers"][0]["amount"] = json!("600000");
    let changed = labor.send(Method::POST, "", body).await;
    assert_eq!(changed.status, StatusCode::CONFLICT);
    let mut wrong = labor.task(11, &["Dũng"], DAY_14, DAY_16);
    wrong["workers"][0]["amount"] = json!("-1");
    let rejected = labor.send(Method::POST, "", wrong).await;
    assert_eq!(rejected.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(amounts().await, saved);

    // Tổ trưởng không ghi tiền được, thêm người không có tiền thì vẫn được
    let leader_id = labor.app.create_user(&labor.admin, "0911111111").await;
    let rights = json!({ "labor.attendance": rights(true, true, true, true) });
    labor
        .app
        .create_group(&labor.admin, "Tổ trưởng", &[&leader_id], rights)
        .await;
    let leader = labor.app.caller("0911111111").await.on("labor.attendance");
    let mut task = labor.task(21, &["Bình"], DAY_14, DAY_16);
    for (amount, status) in [
        (json!("100000"), StatusCode::FORBIDDEN),
        (Value::Null, StatusCode::CREATED),
    ] {
        task["workers"][0]["amount"] = amount;
        let body = Some(task.clone());
        let uri = "/api/labor/attendance";
        let response = labor.app.send(Method::POST, uri, Some(&leader), body).await;
        assert_eq!(response.status, status, "{}", response.body);
    }
}

#[sqlx::test]
async fn open_list_shows_every_unfinished_job_and_start_can_be_undone(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Quá hạn"], &vn_day(-3), &vn_day(-1)).await;
    labor.add(2, &["Hẹn sau"], &vn_day(5), &vn_day(6)).await;
    labor.add(3, &["Xong rồi"], &vn_day(-3), &vn_day(-1)).await;
    let open = async || {
        let list = labor.send(Method::GET, "", Value::Null).await.body;
        list.as_array().unwrap().clone()
    };
    let find = |list: &[Value], name: &str| {
        let item = list.iter().find(|item| item["workerName"] == name);
        item.unwrap().clone()
    };
    let list = open().await;
    assert_eq!(list.len(), 3);
    let work_id: String = find(&list, "Quá hạn")["id"].as_str().unwrap().into();
    let done_id: String = find(&list, "Xong rồi")["id"].as_str().unwrap().into();
    assert_eq!(find(&list, "Quá hạn")["startedOn"], Value::Null);

    // Vào làm một lần, giữ ngày đó. Bấm nhầm thì trở lại chưa vào làm
    let now = Utc::now().to_rfc3339();
    let response = check_in(&labor, 1, &work_id, &now).await;
    assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    assert_eq!(find(&open().await, "Quá hạn")["startedOn"], vn_day(0));
    let start = format!("/{work_id}/start");
    for _ in 0..2 {
        let undone = labor.send(Method::DELETE, &start, Value::Null).await;
        assert_eq!(undone.status, StatusCode::NO_CONTENT, "{}", undone.body);
    }
    assert_eq!(find(&open().await, "Quá hạn")["startedOn"], Value::Null);

    // Xong trễ thì hôm nay vẫn còn thấy, và không bỏ Vào làm được nữa
    let done = format!("/{done_id}/done");
    labor
        .send(Method::PUT, &done, json!({ "isDone": true }))
        .await;
    assert_eq!(find(&open().await, "Xong rồi")["status"], "done");
    assert!(labor.names(&vn_day(0)).await.contains(&"Xong rồi".into()));
    let undone = labor
        .send(Method::DELETE, &format!("/{done_id}/start"), Value::Null)
        .await;
    assert_eq!(undone.status, StatusCode::CONFLICT);
}
