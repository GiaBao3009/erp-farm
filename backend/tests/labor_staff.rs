mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, TestApp, rights};

const STAFF: &str = "/api/labor/staff";
const SALARIES: &str = "/api/labor/salaries";
// Tháng đã qua để test không phụ thuộc hôm nay
const MONTH: &str = "2026-11-15";

async fn send(
    app: &TestApp,
    method: Method,
    uri: &str,
    caller: &Caller,
    body: Value,
) -> StatusCode {
    app.send(method, uri, Some(caller), Some(body)).await.status
}

async fn read(app: &TestApp, uri: &str, caller: &Caller) -> Value {
    let response = app.get(uri, caller).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    response.body
}

/// Thêm một người, trả về id.
async fn add(app: &TestApp, caller: &Caller, name: &str) -> String {
    let body = json!({ "name": name, "position": " Kỹ thuật ", "isActive": true });
    let status = send(app, Method::POST, STAFF, caller, body).await;
    assert_eq!(status, StatusCode::CREATED);
    let list = read(app, &format!("{STAFF}?month={MONTH}"), caller).await;
    let person = list.as_array().unwrap().iter().find(|p| p["name"] == name);
    person.unwrap()["id"].as_str().unwrap().into()
}

async fn mark(app: &TestApp, caller: &Caller, id: &str, date: &str, status: Value) -> StatusCode {
    let body = json!({ "date": date, "status": status });
    send(
        app,
        Method::PUT,
        &format!("{STAFF}/{id}/days"),
        caller,
        body,
    )
    .await
}

fn number(value: &Value) -> f64 {
    value.as_str().unwrap().parse().unwrap()
}

#[sqlx::test]
async fn days_are_counted_by_month(db: PgPool) {
    let app = TestApp::new(db);
    let caller = app.admin().await.on("labor.staff");
    let id = add(&app, &caller, "Người A").await;

    for (date, status) in [
        ("2026-10-31", json!("full")), // Tháng khác
        ("2026-11-01", json!("off")),
        ("2026-11-01", json!("full")), // Chấm lại thì ghi đè
        ("2026-11-02", json!("half")),
        ("2026-11-03", json!("off")),
        ("2026-11-04", json!("full")),
        ("2026-11-04", json!(null)), // Bỏ chấm
        ("2026-11-30", json!("full")),
        ("2026-12-01", json!("full")), // Tháng khác
    ] {
        assert_eq!(
            mark(&app, &caller, &id, date, status).await,
            StatusCode::NO_CONTENT
        );
    }
    let list = read(&app, &format!("{STAFF}?month={MONTH}"), &caller).await;
    assert_eq!(list[0]["position"], "Kỹ thuật");
    assert_eq!(number(&list[0]["workedDays"]), 2.5);
    assert_eq!(list[0]["offDays"], 1);
    assert_eq!(list[0]["days"].as_array().unwrap().len(), 4);
    assert_eq!(
        list[0]["days"][1],
        json!({ "date": "2026-11-02", "status": "half", "works": [] })
    );

    // Ngày chưa tới, tên trùng, tên trống
    let future = mark(&app, &caller, &id, "2099-01-01", json!("full")).await;
    assert_eq!(future, StatusCode::UNPROCESSABLE_ENTITY);
    for (name, expected) in [
        ("Người A", StatusCode::CONFLICT),
        (" ", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let body = json!({ "name": name, "position": "Quản lý", "isActive": true });
        assert_eq!(
            send(&app, Method::POST, STAFF, &caller, body).await,
            expected
        );
    }
}

#[sqlx::test]
async fn salary_is_paid_once_then_locked(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let staff = admin.on("labor.staff");
    let caller = admin.on("labor.salaries");
    let monthly = add(&app, &staff, "Lương tháng").await;
    let daily = add(&app, &staff, "Lương ngày").await;
    add(&app, &staff, "Chưa đặt lương").await;
    for id in [&monthly, &daily] {
        mark(&app, &staff, id, "2026-11-02", json!("full")).await;
        mark(&app, &staff, id, "2026-11-03", json!("half")).await;
        mark(&app, &staff, id, "2026-11-04", json!("off")).await;
    }
    for (id, method, rate) in [
        (&monthly, "monthly", "9000000"),
        (&daily, "daily", "300001"),
    ] {
        let body = json!({ "payMethod": method, "payRate": rate });
        let uri = format!("{SALARIES}/{id}/rate");
        assert_eq!(
            send(&app, Method::PUT, &uri, &caller, body).await,
            StatusCode::NO_CONTENT
        );
    }

    // Lương tháng không trừ ngày nghỉ. Lương ngày: 1,5 x 300.001 = 450.001,5, làm tròn 450.002
    let uri = format!("{SALARIES}?month={MONTH}");
    let report = read(&app, &uri, &caller).await;
    assert_eq!(number(&report["items"][0]["amount"]), 9_000_000.0);
    assert_eq!(number(&report["items"][1]["amount"]), 450_002.0);
    assert_eq!(report["items"][2]["amount"], Value::Null);
    assert_eq!(number(&report["unpaid"]), 9_450_002.0);

    // Số tiền đang thấy đã cũ thì không trả. Trả lần hai thì báo
    let payment = format!("{SALARIES}/{daily}/payment");
    let pay = |amount: &str| json!({ "month": MONTH, "paidOn": "2026-12-05", "amount": amount });
    for (amount, expected) in [
        ("300001", StatusCode::CONFLICT),
        ("450002", StatusCode::CREATED),
        ("450002", StatusCode::CONFLICT),
    ] {
        assert_eq!(
            send(&app, Method::POST, &payment, &caller, pay(amount)).await,
            expected
        );
    }

    // Trả rồi thì khóa ngày công, đổi mức lương không đổi tháng đã trả
    let locked = mark(&app, &staff, &daily, "2026-11-05", json!("full")).await;
    assert_eq!(locked, StatusCode::CONFLICT);
    let body = json!({ "payMethod": "daily", "payRate": "999999" });
    send(
        &app,
        Method::PUT,
        &format!("{SALARIES}/{daily}/rate"),
        &caller,
        body,
    )
    .await;
    let report = read(&app, &uri, &caller).await;
    assert_eq!(number(&report["paid"]), 450_002.0);
    assert_eq!(number(&report["items"][1]["payRate"]), 300_001.0);
    assert_eq!(report["items"][1]["paidOn"], "2026-12-05");

    // Cộng vào Chi phí theo ngày trả, thành phần riêng
    let summary = "/api/finance/expenses/summary?from=2026-12-01&to=2026-12-31";
    let expenses = read(&app, summary, &admin.on("finance.expenses")).await;
    assert_eq!(number(&expenses["salaries"]["amount"]), 450_002.0);
    assert_eq!(expenses["salaries"]["count"], 1);
    assert_eq!(number(&expenses["total"]), 450_002.0);

    // Hủy lần trả thì chấm công lại được
    let cancel = format!("{payment}?month={MONTH}");
    let cancelled = app
        .send(Method::DELETE, &cancel, Some(&caller), None)
        .await
        .status;
    assert_eq!(cancelled, StatusCode::NO_CONTENT);
    let reopened = mark(&app, &staff, &daily, "2026-11-05", json!("full")).await;
    assert_eq!(reopened, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn manager_marks_days_but_never_sees_salaries(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let id = add(&app, &admin.on("labor.staff"), "Người A").await;
    let salaries = admin.on("labor.salaries");
    let rate = json!({ "payMethod": "monthly", "payRate": "9000000" });
    let uri = format!("{SALARIES}/{id}/rate");
    send(&app, Method::PUT, &uri, &salaries, rate.clone()).await;
    let pay = json!({ "month": MONTH, "paidOn": "2026-12-05", "amount": "9000000" });
    let payment = format!("{SALARIES}/{id}/payment");
    assert_eq!(
        send(&app, Method::POST, &payment, &salaries, pay.clone()).await,
        StatusCode::CREATED
    );

    let manager = app.create_user(&admin, "0900000002").await;
    let permissions = json!({
        "labor.staff": rights(true, true, true, false),
        "finance.expenses": rights(true, false, false, false),
    });
    app.create_group(&admin, "Quản lý vườn", &[&manager], permissions)
        .await;
    let manager = app.caller("0900000002").await;

    let staff = manager.on("labor.staff");
    assert_eq!(
        mark(&app, &staff, &id, "2026-12-01", json!("full")).await,
        StatusCode::NO_CONTENT
    );
    let list = read(&app, &format!("{STAFF}?month={MONTH}"), &staff).await;
    let text = list.to_string();
    assert!(
        !text.contains("9000000") && !text.contains("pay"),
        "lộ lương: {text}"
    );

    // Mượn quyền của màn hình chấm công cũng không gọi được API lương
    for caller in [&staff, &manager.on("labor.salaries")] {
        let report = app.get(&format!("{SALARIES}?month={MONTH}"), caller).await;
        assert_eq!(report.status, StatusCode::FORBIDDEN);
        for (method, uri, body) in [(Method::PUT, &uri, &rate), (Method::POST, &payment, &pay)] {
            assert_eq!(
                send(&app, method, uri, caller, body.clone()).await,
                StatusCode::FORBIDDEN
            );
        }
    }

    // Tổng chi phí của người không được xem lương thì không gồm lương, để không trừ ngược ra được
    let summary = "/api/finance/expenses/summary?from=2026-12-01&to=2026-12-31";
    let expenses = read(&app, summary, &manager.on("finance.expenses")).await;
    assert_eq!(expenses["salaries"], Value::Null);
    assert_eq!(number(&expenses["total"]), 0.0);
}

#[sqlx::test]
async fn staff_can_be_at_several_plots_in_a_day(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let caller = admin.on("labor.staff");
    let id = add(&app, &caller, "Người A").await;
    let today = (chrono::Utc::now() + chrono::TimeDelta::hours(7)).date_naive();
    let today = today.to_string();
    let plots = read(&app, &format!("{STAFF}/plots"), &caller).await;
    let uri = format!("{STAFF}/{id}/works");
    let work = |plot: usize, kind: &str, note: &str| json!({ "date": today, "plotId": plots[plot]["id"], "kind": kind, "note": note });

    // Chưa chấm công, hoặc chấm Nghỉ thì chưa ghi được
    let add_work = async |body| send(&app, Method::POST, &uri, &caller, body).await;
    assert_eq!(
        add_work(work(0, "other", "")).await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    mark(&app, &caller, &id, &today, json!("full")).await;
    // Bấm hai lần chỉ thành một dòng, giữ ghi chú sau
    for (plot, kind, note) in [
        (0, "other", ""),
        (0, "other", " Sửa máy bơm "),
        (1, "watering", ""),
    ] {
        assert_eq!(add_work(work(plot, kind, note)).await, StatusCode::CREATED);
    }

    // Màn hình Đồi canh tác thấy hôm nay ai ở đâu
    let farm = admin.on("farm.plots");
    let board = read(&app, "/api/farm/plots/today", &farm).await;
    let staff = board["staff"].as_array().unwrap();
    assert_eq!(staff.len(), 2);
    assert_eq!(staff[0]["name"], "Người A");
    assert_eq!(staff[0]["plotId"], plots[0]["id"]);
    assert_eq!(staff[0]["note"], "Sửa máy bơm");

    // Bỏ một dòng, rồi chấm lại Nghỉ thì bỏ hết. Ngày công không đổi vì ghi đồi
    let list = read(&app, &format!("{STAFF}?month={today}"), &caller).await;
    assert_eq!(number(&list[0]["workedDays"]), 1.0);
    let work_id = list[0]["days"][0]["works"][0]["id"].as_str().unwrap();
    let removed = send(
        &app,
        Method::DELETE,
        &format!("{uri}/{work_id}"),
        &caller,
        Value::Null,
    )
    .await;
    assert_eq!(removed, StatusCode::NO_CONTENT);
    assert_eq!(
        app.audit_actions("staff_day_works").await,
        ["save", "save", "save", "delete"]
    );
    let board = read(&app, "/api/farm/plots/today", &farm).await;
    assert_eq!(board["staff"].as_array().unwrap().len(), 1);

    // Tưới tất cả các đồi: bấm hai lần vẫn một dòng, không gắn riêng đồi nào
    let all = json!({ "date": today, "plotId": null, "kind": "watering", "note": "" });
    for _ in 0..2 {
        assert_eq!(add_work(all.clone()).await, StatusCode::CREATED);
    }
    let board = read(&app, "/api/farm/plots/today", &farm).await;
    let staff = board["staff"].as_array().unwrap();
    assert_eq!(staff.len(), 2);
    assert_eq!(staff[1]["plotId"], Value::Null);

    mark(&app, &caller, &id, &today, json!("off")).await;
    let board = read(&app, "/api/farm/plots/today", &farm).await;
    assert_eq!(board["staff"], json!([]));
}

#[sqlx::test]
async fn monthly_pay_is_split_when_someone_joins_or_leaves(db: PgPool) {
    let app = TestApp::new(db.clone());
    let admin = app.admin().await;
    let staff = admin.on("labor.staff");
    let salaries = admin.on("labor.salaries");

    // Thêm người kèm ngày vào làm và mức lương. 9.000.000 / 30 x 15 ngày = 4.500.000
    let body = json!({
        "name": "Người mới", "position": "Kỹ thuật", "startedOn": "2026-11-16",
        "rate": { "payMethod": "monthly", "payRate": "9000000" },
    });
    let status = send(&app, Method::POST, STAFF, &staff, body).await;
    assert_eq!(status, StatusCode::CREATED);
    let list = read(&app, &format!("{STAFF}?month={MONTH}"), &staff).await;
    let id: String = list[0]["id"].as_str().unwrap().into();
    assert_eq!(list[0]["startedOn"], "2026-11-16");

    // Trước ngày vào làm thì không chấm được
    let early = mark(&app, &staff, &id, "2026-11-15", json!("full")).await;
    assert_eq!(early, StatusCode::UNPROCESSABLE_ENTITY);
    mark(&app, &staff, &id, "2026-11-16", json!("off")).await;

    // Nghỉ lẻ không trừ. Tháng 10 chưa vào làm nên không có trong bảng lương
    let uri = format!("{SALARIES}?month={MONTH}");
    let report = read(&app, &uri, &salaries).await;
    assert_eq!(number(&report["items"][0]["amount"]), 4_500_000.0);
    assert_eq!(report["items"][0]["part"]["days"], 15);
    assert_eq!(report["items"][0]["part"]["monthDays"], 30);
    let october = read(&app, &format!("{SALARIES}?month=2026-10-01"), &salaries).await;
    assert_eq!(october["items"], json!([]));

    // Thẻ Tiền công thấy khoản này là cần trả, trả đúng số đã chia
    let wages = "/api/labor/work-orders/wages";
    let orders = admin.on("labor.work-orders");
    let board = read(&app, wages, &orders).await;
    assert_eq!(number(&board["dueTotal"]), 4_500_000.0);
    assert_eq!(board["salaries"]["due"][0]["month"], "2026-11-01");
    let payment = format!("{SALARIES}/{id}/payment");
    let pay = |amount: &str| json!({ "month": MONTH, "paidOn": "2026-12-05", "amount": amount });
    for (amount, expected) in [
        ("9000000", StatusCode::CONFLICT),
        ("4500000", StatusCode::CREATED),
    ] {
        let status = send(&app, Method::POST, &payment, &salaries, pay(amount)).await;
        assert_eq!(status, expected);
    }
    let board = read(&app, wages, &orders).await;
    assert_eq!(number(&board["dueTotal"]), 0.0);
    assert_eq!(board["salaries"]["paid"][0]["paidOn"], "2026-12-05");

    // Nghỉ hẳn từ hôm nay, bấm hai lần vẫn vậy. Làm lại ngay trong tháng thì coi như chưa nghỉ
    let left = format!("{STAFF}/{id}/left");
    let person = async || read(&app, &format!("{STAFF}?month={MONTH}"), &staff).await[0].clone();
    for _ in 0..2 {
        let body = json!({ "isLeft": true });
        let status = send(&app, Method::PUT, &left, &staff, body).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let gone = person().await;
    assert_eq!(gone["isActive"], false);
    assert!(gone["endedOn"].is_string());
    send(&app, Method::PUT, &left, &staff, json!({ "isLeft": false })).await;
    let back = person().await;
    assert_eq!(
        (&back["isActive"], &back["endedOn"]),
        (&json!(true), &Value::Null)
    );
    assert_eq!(back["startedOn"], "2026-11-16");

    // Nghỉ từ tháng trước: còn tháng chưa trả thì chưa cho làm lại, trả xong thì vào làm từ hôm nay
    let quit = "UPDATE staff SET is_active = FALSE, ended_on = '2026-11-20'";
    sqlx::raw_sql(quit).execute(&db).await.unwrap();
    let unpaid = "INSERT INTO staff_days (staff_id, work_date, status, marked_by)
                  SELECT s.id, '2026-10-31', 'full', u.id FROM staff s CROSS JOIN users u LIMIT 1";
    sqlx::raw_sql(unpaid).execute(&db).await.unwrap();
    let again = json!({ "isLeft": false });
    let status = send(&app, Method::PUT, &left, &staff, again.clone()).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let clean = "DELETE FROM staff_days WHERE work_date = '2026-10-31'";
    sqlx::raw_sql(clean).execute(&db).await.unwrap();
    send(&app, Method::PUT, &left, &staff, again).await;
    let today = (chrono::Utc::now() + chrono::TimeDelta::hours(7)).date_naive();
    assert_eq!(person().await["startedOn"], today.to_string());
}

#[sqlx::test]
async fn only_salary_people_see_or_set_pay(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let rate = json!({ "payMethod": "monthly", "payRate": "9000000" });
    let body = json!({ "name": "Người A", "position": "Kỹ thuật", "rate": rate });
    let staff = admin.on("labor.staff");
    send(&app, Method::POST, STAFF, &staff, body).await;
    let list = read(&app, &format!("{STAFF}?month={MONTH}"), &staff).await;
    let id: String = list[0]["id"].as_str().unwrap().into();
    mark(&app, &staff, &id, "2026-11-02", json!("full")).await;

    let manager = app.create_user(&admin, "0900000002").await;
    let permissions = json!({
        "labor.staff": rights(true, true, true, false),
        "labor.work-orders": rights(true, false, true, false),
    });
    app.create_group(&admin, "Quản lý vườn", &[&manager], permissions)
        .await;
    let manager = app.caller("0900000002").await;

    // Thêm người kèm lương thì bị chặn, không kèm thì được. Không cho ai nghỉ hẳn được
    let staff = manager.on("labor.staff");
    let with_rate = json!({ "name": "Người B", "position": "Kỹ thuật", "rate": rate });
    let status = send(&app, Method::POST, STAFF, &staff, with_rate).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    add(&app, &staff, "Người B").await;
    let left = format!("{STAFF}/{id}/left");
    let status = send(&app, Method::PUT, &left, &staff, json!({ "isLeft": true })).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Thẻ Tiền công của người này không có lương, tổng cũng không gồm lương
    let wages = "/api/labor/work-orders/wages";
    let board = read(&app, wages, &manager.on("labor.work-orders")).await;
    assert_eq!(board["salaries"], Value::Null);
    assert_eq!(board["salaryDueAmount"], Value::Null);
    assert_eq!(number(&board["dueTotal"]), 0.0);
    let board = read(&app, wages, &admin.on("labor.work-orders")).await;
    assert_eq!(number(&board["dueTotal"]), 9_000_000.0);
    assert_eq!(board["salaries"]["unrated"][0]["name"], "Người B");
}
