mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Labor, rights};

const DASHBOARD: &str = "/api/overview/dashboard";
const SCREEN: &str = "overview.dashboard";

fn vn_day(offset: i64) -> String {
    let today = (Utc::now() + TimeDelta::hours(7)).date_naive();
    (today + TimeDelta::days(offset)).to_string()
}

#[sqlx::test]
async fn hills_know_their_place_on_the_map(db: PgPool) {
    let labor = Labor::new(db).await;
    // Đổi tên đồi thì vẫn đúng chỗ trên bản đồ
    sqlx::query("UPDATE hills SET name = 'Đồi nhà' WHERE name = 'Đồi 1'")
        .execute(&labor.app.db)
        .await
        .unwrap();

    let body = labor.app.get(DASHBOARD, &labor.admin.on(SCREEN)).await.body;
    // Khóa để trình duyệt tải ảnh vệ tinh
    assert_eq!(body["imageryKey"], "khoa-gia");

    let hills: Vec<_> = body["hills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hill| {
            (
                hill["name"].as_str().unwrap(),
                hill["mapNumber"].as_i64().unwrap(),
                hill["activePlotCount"].as_i64().unwrap(),
            )
        })
        .collect();
    // Đồi 5 còn là đất rừng nên không có lô nào đang dùng
    assert_eq!(
        hills,
        [
            ("Đồi nhà", 1, 1),
            ("Đồi 2", 2, 1),
            ("Đồi 3", 3, 1),
            ("Đồi 4", 4, 1),
            ("Đồi 5", 5, 0),
        ]
    );
}

#[sqlx::test]
async fn counts_people_and_unfinished_payments(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn", "An"], &vn_day(-1), &vn_day(1)).await;
    let work_id = labor.work_id(&vn_day(0), "Tuấn").await;
    let done = json!({ "isDone": true });
    labor
        .send(Method::PUT, &format!("/{work_id}/done"), done)
        .await;

    let body = labor.app.get(DASHBOARD, &labor.admin.on(SCREEN)).await.body;

    assert_eq!(body["date"], vn_day(0));
    assert_eq!(
        body["location"],
        json!({ "latitude": 10.5, "longitude": 106.25 })
    );
    assert_eq!(body["labor"]["today"].as_array().unwrap().len(), 2);
    assert_eq!(
        body["payroll"],
        json!({ "unpricedCount": 2, "unpaidCount": 1 })
    );
}

#[sqlx::test]
async fn people_only_see_what_they_are_allowed_to(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["Tuấn"], &vn_day(0), &vn_day(0)).await;
    let view = rights(true, false, false, false);
    let groups = [
        ("0911111111", json!({ SCREEN: view })),
        (
            "0911111112",
            json!({ SCREEN: view, "labor.attendance": view }),
        ),
        ("0911111113", json!({ "labor.attendance": view })),
    ];
    let mut responses = Vec::new();
    for (phone, permissions) in groups {
        let id = labor.app.create_user(&labor.admin, phone).await;
        labor
            .app
            .create_group(&labor.admin, phone, &[&id], permissions)
            .await;
        let caller = labor.app.caller(phone).await.on(SCREEN);
        responses.push(labor.app.get(DASHBOARD, &caller).await);
    }

    // Chỉ có Tổng quan: không thấy người, không thấy tiền
    assert_eq!(responses[0].status, StatusCode::OK);
    assert_eq!(responses[0].body["labor"], Value::Null);
    assert_eq!(responses[0].body["payroll"], Value::Null);
    // Tổ trưởng: thấy người, không thấy tiền
    let leader = &responses[1].body;
    assert_eq!(leader["labor"]["today"][0]["workerName"], "Tuấn");
    assert_eq!(leader["payroll"], Value::Null);
    let text = leader.to_string();
    for money in ["amount", "unitPrice", "deduction", "pricingMethod"] {
        assert!(!text.contains(money), "lộ {money}");
    }
    // Không có quyền Tổng quan
    assert_eq!(responses[2].status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn popup_shows_recent_work_quarantine_and_open_incidents(db: PgPool) {
    let labor = Labor::new(db).await;
    let add_logs = "INSERT INTO farm_logs (request_id, kind, plot_id, done_on, quarantine_days, note, created_by,
                                cancelled_by, cancelled_at)
         SELECT gen_random_uuid(), v.kind, (SELECT id FROM plots ORDER BY id LIMIT 1), $1::date - v.ago, v.wait, '',
                u.id,
                CASE WHEN v.gone THEN u.id END, CASE WHEN v.gone THEN now() END
         FROM (VALUES ('watering', 0, NULL::int, FALSE), ('watering', 29, NULL, FALSE),
                      ('watering', 30, NULL, FALSE), ('watering', 1, NULL, TRUE),
                      ('spraying', 2, 7, FALSE)) v(kind, ago, wait, gone),
              (SELECT id FROM users LIMIT 1) u";
    sqlx::query(add_logs)
        .bind((Utc::now() + TimeDelta::hours(7)).date_naive())
        .execute(&labor.app.db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO incidents (request_id, description, created_by)
         SELECT gen_random_uuid(), 'Ống vỡ', id FROM users LIMIT 1",
    )
    .execute(&labor.app.db)
    .await
    .unwrap();
    let admin = labor.admin.on(SCREEN);

    // Thông báo: đồi đang cách ly, sự cố chưa xử lý
    let body = labor.app.get(DASHBOARD, &admin).await.body;
    assert_eq!(body["quarantines"][0]["until"], vn_day(5));
    assert_eq!(body["openIncidents"][0]["description"], "Ống vỡ");

    // Mỗi loại việc một dòng, 30 ngày tính cả hôm nay, dòng đã hủy không tính
    let uri = format!("{DASHBOARD}/history");
    let history = labor.app.get(&uri, &admin).await.body;
    let recent = history["recent"].as_array().unwrap();
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0]["kind"], "watering");
    assert_eq!(recent[0]["doneOn"], vn_day(0));
    assert_eq!(recent[0]["count30Days"], 2);
    assert_eq!(recent[1]["count30Days"], 1);
    assert_eq!(history["timeline"].as_array().unwrap().len(), 4);

    // Chỉ xem được Tổng quan thì không thấy sự cố, cách ly và lịch sử
    let view = json!({ SCREEN: rights(true, false, false, false) });
    let staff_id = labor.app.create_user(&labor.admin, "0911111111").await;
    labor
        .app
        .create_group(&labor.admin, "Chỉ xem", &[&staff_id], view)
        .await;
    let staff = labor.app.caller("0911111111").await.on(SCREEN);
    let body = labor.app.get(DASHBOARD, &staff).await.body;
    assert_eq!(body["openIncidents"], Value::Null);
    assert_eq!(body["quarantines"], Value::Null);
    let denied = labor.app.get(&uri, &staff).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn people_working_are_counted_once(db: PgPool) {
    let labor = Labor::new(db).await;
    // An làm hai việc, Bình đã xong, Chín chưa vào làm. Thời hạn dài để việc trễ, việc tới hạn đều có
    labor
        .add(1, &["An", "Bình"], &vn_day(-9), &vn_day(-2))
        .await;
    labor
        .add(20, &["An", "Chín"], &vn_day(-1), &vn_day(3))
        .await;
    let admin = labor.admin.on(SCREEN);
    let count =
        async || labor.app.get(DASHBOARD, &admin).await.body["labor"]["peopleCount"].clone();
    assert_eq!(count().await, 0);

    sqlx::query(
        "INSERT INTO attendances (work_order_id, work_date, check_in_at, created_by)
         SELECT o.id, $1, now(), (SELECT id FROM users LIMIT 1)
         FROM work_orders o JOIN workers w ON w.id = o.worker_id
         WHERE w.name IN ('An', 'Bình')",
    )
    .bind((Utc::now() + TimeDelta::hours(7)).date_naive())
    .execute(&labor.app.db)
    .await
    .unwrap();
    assert_eq!(count().await, 2);
    sqlx::query(
        "UPDATE work_orders SET status = 'done', done_at = now()
         WHERE worker_id = (SELECT id FROM workers WHERE name = 'Bình')",
    )
    .execute(&labor.app.db)
    .await
    .unwrap();
    assert_eq!(count().await, 1);

    // Người làm tháng: chấm cả ngày, nửa ngày thì tính, nghỉ thì không
    sqlx::query(
        "WITH people AS (
             INSERT INTO staff (name, position)
             VALUES ('Người A', 'full'), ('Người B', 'half'), ('Người C', 'off')
             RETURNING id, position
         )
         INSERT INTO staff_days (staff_id, work_date, status, marked_by)
         SELECT id, $1, position, (SELECT id FROM users LIMIT 1) FROM people",
    )
    .bind((Utc::now() + TimeDelta::hours(7)).date_naive())
    .execute(&labor.app.db)
    .await
    .unwrap();
    assert_eq!(count().await, 3);
}
