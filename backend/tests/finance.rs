mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, Labor, TestApp, rights, test_id};

const DECEMBER: &str = "from=2026-12-01&to=2026-12-31";

fn expense(request: u8, date: &str, amount: &str) -> Value {
    json!({ "requestId": test_id(request), "spentOn": date, "amount": amount, "note": " Ống béc " })
}

fn entry(request: u8, kind: &str, amount: &str) -> Value {
    json!({
        "requestId": test_id(request), "kind": kind, "enteredOn": "2026-12-05",
        "amount": amount, "party": " Người A ", "note": "",
    })
}

async fn post(app: &TestApp, uri: &str, caller: &Caller, body: Value) -> StatusCode {
    app.send(Method::POST, uri, Some(caller), Some(body))
        .await
        .status
}

async fn read(app: &TestApp, uri: &str, caller: &Caller) -> Value {
    let response = app.get(uri, caller).await;
    assert_eq!(response.status, StatusCode::OK, "{}", response.body);
    response.body
}

/// Ghi thẳng tiền, ngày xong, ngày trả của một thợ. Chuỗi trống là chưa có.
async fn set_work(db: &PgPool, name: &str, amount: &str, deduction: &str, done: &str, paid: &str) {
    sqlx::query(
        "UPDATE work_orders o
         SET pricing_method = CASE WHEN $2 <> '' THEN 'lump_sum' END,
             amount = NULLIF($2, '')::numeric, deduction = $3::numeric,
             deduction_reason = CASE WHEN $3 <> '0' THEN 'Làm ẩu' ELSE '' END,
             done_at = NULLIF($4, '')::timestamptz, paid_at = NULLIF($5, '')::timestamptz,
             status = CASE WHEN $5 <> '' THEN 'paid' WHEN $4 <> '' THEN 'done'
                           ELSE 'in_progress' END
         FROM workers k WHERE k.id = o.worker_id AND k.name = $1",
    )
    .bind(name)
    .bind(amount)
    .bind(deduction)
    .bind(done)
    .bind(paid)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test]
async fn expenses_add_up_paid_labor_bought_supplies_and_others(db: PgPool) {
    let labor = Labor::new(db).await;
    let app = &labor.app;
    let names = ["An", "Bình", "Tuấn"];
    labor.add(1, &names, "2026-12-14", "2026-12-16").await;
    // Trả lúc 0 giờ 30 ngày 1/1 giờ Việt Nam thì thuộc tháng 1, dù giờ quốc tế vẫn là 31/12
    let done = "2026-12-16T10:00:00+07";
    set_work(
        &app.db,
        "An",
        "2000000",
        "200000",
        done,
        "2026-12-31T23:30:00+07",
    )
    .await;
    set_work(
        &app.db,
        "Bình",
        "5000000",
        "0",
        done,
        "2027-01-01T00:30:00+07",
    )
    .await;
    set_work(&app.db, "Tuấn", "7000000", "0", done, "").await;

    // Mua 2,5 x 100.001 = 250.002,5, làm tròn 250.003. Một phiếu chưa ghi giá, một phiếu đã hủy
    sqlx::query(
        "WITH author AS (SELECT id FROM users LIMIT 1),
         supply AS (
             INSERT INTO supplies (name, category, unit) VALUES ('Phân A', 'fertilizer', 'kg')
             RETURNING id
         ), receipts AS (
             INSERT INTO stock_movements
                 (supply_id, kind, quantity, unit_price, moved_on, note, created_by)
             SELECT supply.id, 'receipt', v.quantity, v.price, v.moved_on, v.note, author.id
             FROM supply, author, (VALUES
                 (2.5, 100001, DATE '2026-12-31', ''),
                 (1, NULL, DATE '2026-12-02', ''),
                 (1, 900000, DATE '2026-12-02', 'hủy'),
                 (1, 800000, DATE '2026-11-30', '')
             ) AS v (quantity, price, moved_on, note)
             RETURNING id, supply_id, note
         )
         INSERT INTO stock_movements (supply_id, kind, quantity, moved_on, reverses_id, created_by)
         SELECT r.supply_id, 'reversal', 1, DATE '2026-12-03', r.id, author.id
         FROM receipts r, author WHERE r.note = 'hủy'",
    )
    .execute(&app.db)
    .await
    .unwrap();

    let caller = labor.admin.on("finance.expenses");
    let uri = "/api/finance/expenses";
    for body in [
        expense(20, "2026-12-01", "150000"),
        expense(20, "2026-12-01", "150000"), // Gửi lại do mất sóng
        expense(21, "2026-11-30", "990000"),
    ] {
        assert_eq!(post(app, uri, &caller, body).await, StatusCode::CREATED);
    }

    let summary = read(app, &format!("{uri}/summary?{DECEMBER}"), &caller).await;
    assert_eq!(
        summary["labor"],
        json!({ "amount": "1800000.00", "count": 1 })
    );
    let supplies = json!({ "amount": "250003", "count": 2, "unpricedCount": 1 });
    assert_eq!(summary["supplies"], supplies);
    assert_eq!(summary["otherAmount"], "150000.00");
    assert_eq!(summary["otherCount"], 1);
    assert_eq!(summary["total"], "2200003.00");
    // Tháng 11: phiếu nhập 800.000 và chi khác 990.000. Tăng 410.003 / 1.790.000
    assert_eq!(summary["previousTotal"], "1790000.00");
    assert_eq!(summary["changePercent"], "23");
    let november = "from=2026-11-01&to=2026-11-30";
    let first = read(app, &format!("{uri}/summary?{november}"), &caller).await;
    assert_eq!(first["changePercent"], Value::Null); // Tháng 10 không chi gì

    let list = read(app, &format!("{uri}?{DECEMBER}"), &caller).await;
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["note"], "Ống béc");

    // Cùng mã mà khác nội dung thì phải báo
    let changed = expense(20, "2026-12-01", "160000");
    assert_eq!(post(app, uri, &caller, changed).await, StatusCode::CONFLICT);

    let one = format!("{uri}/{}", list["items"][0]["id"].as_str().unwrap());
    let removed = app.send(Method::DELETE, &one, Some(&caller), None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let list = read(app, &format!("{uri}?{DECEMBER}"), &caller).await;
    assert_eq!(list["items"], json!([]));
}

#[sqlx::test]
async fn debt_to_workers_is_carried_over_from_earlier_months(db: PgPool) {
    let labor = Labor::new(db).await;
    let app = &labor.app;
    let names = ["An", "Bình", "Cúc", "Dũng", "Em"];
    labor.add(1, &names, "2026-11-10", "2026-11-12").await;
    let (november, december) = ("2026-11-12T10:00:00+07", "2026-12-10T10:00:00+07");
    let january = "2027-01-05T10:00:00+07";
    set_work(&app.db, "An", "1000000", "0", november, "").await; // Nợ từ tháng 11
    set_work(&app.db, "Bình", "2000000", "500000", november, december).await; // Trả tháng 12
    set_work(&app.db, "Cúc", "3000000", "0", december, january).await; // Tới hết tháng 12 còn nợ
    set_work(&app.db, "Dũng", "", "0", december, "").await; // Xong mà chưa ghi tiền
    set_work(&app.db, "Em", "4000000", "0", "", "").await; // Chưa xong thì chưa tính

    let caller = labor.admin.on("finance.labor-costs");
    let report = read(
        app,
        &format!("/api/finance/labor-costs?{DECEMBER}"),
        &caller,
    )
    .await;
    let rows: Vec<_> = report["workers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let text = |field: &str| row[field].as_str().unwrap().parse::<f64>().unwrap();
            (
                row["workerName"].as_str().unwrap(),
                row["doneCount"].as_i64().unwrap(),
                text("doneAmount"),
                text("paidAmount"),
                text("unpaidAmount"),
                row["unpricedCount"].as_i64().unwrap(),
                row["isUnpaid"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("An", 0, 0.0, 0.0, 1_000_000.0, 0, true),
            ("Bình", 0, 0.0, 1_500_000.0, 0.0, 0, false),
            ("Cúc", 1, 3_000_000.0, 0.0, 3_000_000.0, 0, true),
            ("Dũng", 1, 0.0, 0.0, 0.0, 1, true),
        ]
    );
    // Tổng cả vườn bằng tổng các dòng
    let total = |field: &str| report[field].as_str().unwrap().parse::<f64>().unwrap();
    assert_eq!(total("doneAmount"), 3_000_000.0);
    assert_eq!(total("paidAmount"), 1_500_000.0);
    assert_eq!(total("unpaidAmount"), 4_000_000.0);
    assert_eq!(report["doneCount"], 2);
    assert_eq!(report["unpricedCount"], 1);
}

#[sqlx::test]
async fn capital_totals_and_what_is_left(db: PgPool) {
    let app = TestApp::new(db);
    let caller = app.admin().await.on("finance.capital");
    let uri = "/api/finance/capital";
    for (number, kind, amount) in [
        (1, "contribution", "9000000"),
        (2, "loan", "5000000"),
        (3, "loan", "1000000"),
        (4, "loan_repayment", "2000000"),
        (5, "loan_interest", "300000"),
        (6, "deposit", "800000"),
        (7, "deposit_withdrawal", "500000"),
        (8, "advance", "700000"),
        (9, "advance_return", "100000"),
        (10, "investment", "4000000"),
        (11, "deposit_interest", "20000"),
    ] {
        let status = post(&app, uri, &caller, entry(number, kind, amount)).await;
        assert_eq!(status, StatusCode::CREATED, "{kind}");
    }

    let summary = read(&app, &format!("{uri}/summary"), &caller).await;
    assert_eq!(summary["loanLeft"], "4000000.00");
    assert_eq!(summary["depositLeft"], "300000.00");
    assert_eq!(summary["advanceLeft"], "600000.00");
    let totals = summary["totals"].as_array().unwrap();
    assert!(totals.contains(&json!({ "kind": "loan", "amount": "6000000.00" })));

    let loans = read(&app, &format!("{uri}?kind=loan"), &caller).await;
    assert_eq!(loans["items"].as_array().unwrap().len(), 2);
    assert_eq!(loans["items"][0]["party"], "Người A");

    let one = format!("{uri}/{}", loans["items"][0]["id"].as_str().unwrap());
    let removed = app.send(Method::DELETE, &one, Some(&caller), None).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let again = app.send(Method::DELETE, &one, Some(&caller), None).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn invalid_input_is_rejected(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let expenses = admin.on("finance.expenses");
    let capital = admin.on("finance.capital");

    for (field, value) in [
        ("amount", json!("0")),
        ("amount", json!("1000.5")),
        ("note", json!(" ")),
    ] {
        let mut body = expense(1, "2026-12-01", "1000");
        body[field] = value;
        let status = post(&app, "/api/finance/expenses", &expenses, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
    }
    for (field, value) in [("amount", json!("-1")), ("party", json!(" "))] {
        let mut body = entry(1, "loan", "1000");
        body[field] = value;
        let status = post(&app, "/api/finance/capital", &capital, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{field}");
    }
    let reversed = "/api/finance/expenses/summary?from=2026-12-02&to=2026-12-01";
    let status = app.get(reversed, &expenses).await.status;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test]
async fn shareholders_only_view_capital(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let shareholder = app.create_user(&admin, "0900000002").await;
    let manager = app.create_user(&admin, "0900000003").await;
    // Nhóm có sẵn sau khi chạy migration, quản trị chỉ việc thêm người
    sqlx::query(
        "INSERT INTO permission_group_users (group_id, user_id)
         SELECT id, $1::uuid FROM permission_groups WHERE name = 'Cổ đông góp vốn'",
    )
    .bind(&shareholder)
    .execute(&app.db)
    .await
    .unwrap();
    let all = rights(true, true, false, true);
    let permissions = json!({ "finance.expenses": all });
    app.create_group(&admin, "Quản lý", &[&manager], permissions)
        .await;
    let shareholder = app.caller("0900000002").await;
    let manager = app.caller("0900000003").await;

    let capital = "/api/finance/capital";
    let caller = shareholder.on("finance.capital");
    read(&app, capital, &caller).await;
    read(&app, &format!("{capital}/summary"), &caller).await;
    let status = post(&app, capital, &caller, entry(1, "loan", "1000")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let one = format!("{capital}/{}", test_id(1));
    let removed = app.send(Method::DELETE, &one, Some(&caller), None).await;
    assert_eq!(removed.status, StatusCode::FORBIDDEN);

    // Cổ đông không thấy chi phí, nhân công. Quản lý không thấy vốn
    let expenses = format!("/api/finance/expenses?{DECEMBER}");
    let labor = format!("/api/finance/labor-costs?{DECEMBER}");
    for (uri, caller) in [
        (&expenses, shareholder.on("finance.expenses")),
        (&labor, shareholder.on("finance.labor-costs")),
        (&capital.to_string(), manager.on("finance.capital")),
        (&capital.to_string(), manager.on("finance.expenses")),
    ] {
        let status = app.get(uri, &caller).await.status;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    assert_eq!(
        app.get(&expenses, &manager.on("finance.expenses"))
            .await
            .status,
        StatusCode::OK
    );
}
