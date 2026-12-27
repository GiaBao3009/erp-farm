mod common;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Labor, rights, test_id};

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
    // Hôm qua Tuấn vào làm 2 lần: vẫn là một người
    for (number, hour) in [(10, "01"), (11, "06")] {
        let body = json!({
            "id": test_id(number),
            "workOrderId": work_id,
            "checkInAt": format!("{}T{hour}:00:00Z", vn_day(-1)),
            "checkOutAt": format!("{}T{hour}:30:00Z", vn_day(-1)),
            "isManual": true,
        });
        let response = labor.send(Method::POST, "/entries", body).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
    }
    let done = json!({ "isDone": true });
    labor
        .send(Method::PUT, &format!("/{work_id}/done"), done)
        .await;

    let body = labor.app.get(DASHBOARD, &labor.admin.on(SCREEN)).await.body;

    assert_eq!(body["date"], vn_day(0));
    assert_eq!(body["labor"]["today"].as_array().unwrap().len(), 2);
    let days = body["labor"]["dailyCounts"].as_array().unwrap();
    assert_eq!(days.len(), 14);
    assert_eq!(days[0], json!({ "date": vn_day(-13), "workerCount": 0 }));
    assert_eq!(days[12], json!({ "date": vn_day(-1), "workerCount": 1 }));
    assert_eq!(days[13], json!({ "date": vn_day(0), "workerCount": 0 }));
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
