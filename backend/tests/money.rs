//! Luồng tiền: tiền mặt và ngân hàng, trả hộ, hạn vay, khoản còn phải trả, trả thợ nhiều đợt.

mod common;

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, Labor, TestApp, test_id};

const LEDGER: &str = "/api/capital/ledger";
const PAYABLES: &str = "/api/capital/payables";
const EXPENSES: &str = "/api/finance/expenses";
const DECEMBER: &str = "from=2026-12-01&to=2026-12-31";

fn entry(request: u8, kind: &str, amount: &str, more: Value) -> Value {
    let body = json!({
        "requestId": test_id(request), "kind": kind, "enteredOn": "2026-12-05",
        "amount": amount, "party": "Người A", "note": "",
    });
    with(body, more)
}

fn expense(request: u8, amount: &str, more: Value) -> Value {
    let body = json!({
        "requestId": test_id(request), "spentOn": "2026-12-06", "amount": amount, "note": "Ống",
    });
    with(body, more)
}

fn with(mut body: Value, more: Value) -> Value {
    let Value::Object(more) = more else {
        panic!("phải là object");
    };
    body.as_object_mut().unwrap().extend(more);
    body
}

struct Money {
    app: TestApp,
    ledger: Caller,
    payables: Caller,
    expenses: Caller,
}

impl Money {
    async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let admin = app.admin().await;
        Self {
            ledger: admin.on("capital.ledger"),
            payables: admin.on("capital.payables"),
            expenses: admin.on("finance.expenses"),
            app,
        }
    }

    async fn send(&self, method: Method, uri: &str, body: Option<Value>) -> StatusCode {
        let caller = if uri.starts_with(PAYABLES) {
            &self.payables
        } else if uri.starts_with(EXPENSES) {
            &self.expenses
        } else {
            &self.ledger
        };
        self.app.send(method, uri, Some(caller), body).await.status
    }

    async fn add(&self, uri: &str, body: Value) {
        let status = self.send(Method::POST, uri, Some(body.clone())).await;
        assert_eq!(status, StatusCode::CREATED, "{uri} {body}");
    }

    async fn is_rejected(&self, method: Method, uri: &str, body: Value) {
        let status = self.send(method, uri, Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri} {body}");
    }

    async fn read(&self, uri: &str) -> Value {
        let caller = if uri.starts_with(PAYABLES) {
            &self.payables
        } else {
            &self.ledger
        };
        let response = self.app.get(uri, caller).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    }

    /// Tổng từng ngày của tháng 12 trong Sổ ghi.
    async fn day_totals(&self) -> BTreeMap<String, f64> {
        let book = self
            .read(&format!("{LEDGER}?{DECEMBER}&pageSize=100"))
            .await;
        let lines = book["items"].as_array().unwrap();
        lines
            .iter()
            .map(|line| {
                let total = line["dayTotal"].as_str().unwrap().parse().unwrap();
                (line["movedOn"].as_str().unwrap().into(), total)
            })
            .collect()
    }

    /// Quỹ, tiền mặt, ngân hàng. Hai chỗ cộng lại phải luôn bằng quỹ.
    async fn balances(&self) -> (f64, f64, f64) {
        let summary = self.read(&format!("{LEDGER}/summary")).await;
        let number = |field: &str| summary[field].as_str().unwrap().parse::<f64>().unwrap();
        let (fund, cash, bank) = (number("fundLeft"), number("cashLeft"), number("bankLeft"));
        assert!((fund - cash - bank).abs() < 0.001, "{fund} {cash} {bank}");
        let month = self.read(&format!("{LEDGER}/month?{DECEMBER}")).await;
        assert_eq!(month["closing"], summary["fundLeft"]);
        // Sổ ghi cộng từng ngày cũng phải ra đúng số đó
        let flow = |field: &str| month[field].as_str().unwrap().parse::<f64>().unwrap();
        let days = self.day_totals().await.into_values().sum::<f64>();
        assert!(
            (days - flow("closing") + flow("opening")).abs() < 0.001,
            "{days}"
        );
        (fund, cash, bank)
    }
}

#[sqlx::test]
async fn cash_and_bank_always_add_up_to_the_fund(db: PgPool) {
    let money = Money::new(db).await;
    let cash = json!({ "paidFrom": "cash" });
    let member = json!({ "paidFrom": "member", "payer": " Bình " });

    money
        .add(LEDGER, entry(1, "contribution", "10000000", json!({})))
        .await;
    money
        .add(LEDGER, entry(2, "contribution", "2000000", cash.clone()))
        .await;
    // Rút tiền mặt không làm quỹ thay đổi
    money
        .add(LEDGER, entry(3, "cash_withdrawal", "3000000", json!({})))
        .await;
    assert_eq!(money.balances().await, (12e6, 5e6, 7e6));

    // Chi tiền mặt giảm tiền mặt. Trả hộ bằng tiền túi không làm quỹ giảm, vườn nợ lại Bình
    money.add(EXPENSES, expense(4, "1000000", cash)).await;
    money
        .add(EXPENSES, expense(5, "400000", member.clone()))
        .await;
    money
        .add(LEDGER, entry(6, "asset_purchase", "600000", member))
        .await;
    assert_eq!(money.balances().await, (11e6, 4e6, 7e6));
    let summary = money.read(&format!("{LEDGER}/summary")).await;
    assert_eq!(
        summary["memberDebts"],
        json!([{ "name": "Bình", "amount": "1000000.00" }])
    );
    assert_eq!(summary["memberAdvanceLeft"], "1000000.00");

    // Trả lại Bình thì quỹ mới giảm
    let back = json!({ "party": "bình", "paidFrom": "bank" });
    money
        .add(LEDGER, entry(7, "member_advance_return", "1000000", back))
        .await;
    assert_eq!(money.balances().await, (10e6, 4e6, 6e6));
    let summary = money.read(&format!("{LEDGER}/summary")).await;
    assert_eq!(summary["memberDebts"], json!([]));

    // Nộp lại vào ngân hàng
    money
        .add(LEDGER, entry(8, "cash_deposit", "1500000", json!({})))
        .await;
    assert_eq!(money.balances().await, (10e6, 2.5e6, 7.5e6));

    // Trả hộ phải có tên, góp vốn không ghi trả hộ được, chỉ Kho mới mua chịu được
    let nameless = expense(9, "1000", json!({ "paidFrom": "member" }));
    money.is_rejected(Method::POST, EXPENSES, nameless).await;
    let credit = expense(9, "1000", json!({ "paidFrom": "credit" }));
    money.is_rejected(Method::POST, EXPENSES, credit).await;
    let member = json!({ "paidFrom": "member", "payer": "Bình" });
    let wrong = entry(9, "contribution", "1000", member);
    money.is_rejected(Method::POST, LEDGER, wrong).await;
}

#[sqlx::test]
async fn saved_expenses_and_entries_can_be_edited(db: PgPool) {
    let money = Money::new(db).await;
    money
        .add(LEDGER, entry(1, "contribution", "5000000", json!({})))
        .await;
    money.add(EXPENSES, expense(2, "1000000", json!({}))).await;

    let rows = money
        .app
        .get(&format!("{EXPENSES}?{DECEMBER}"), &money.expenses)
        .await
        .body;
    let uri = format!("{EXPENSES}/{}", rows["items"][0]["id"].as_str().unwrap());
    let saved = money.app.get(&uri, &money.expenses).await.body;
    assert_eq!(saved["amount"], "1000000.00");
    let edited = expense(2, "300000", json!({ "note": "Sửa", "paidFrom": "bank" }));
    let status = money.send(Method::PUT, &uri, Some(edited)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let rows = money
        .read(&format!("{LEDGER}?{DECEMBER}&kind=contribution"))
        .await;
    let uri = format!("{LEDGER}/{}", rows["items"][0]["id"].as_str().unwrap());
    let edited = entry(1, "contribution", "6000000", json!({ "paidFrom": "cash" }));
    let status = money.send(Method::PUT, &uri, Some(edited)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(money.balances().await, (5.7e6, 6e6, -0.3e6));

    // Số cũ còn trong nhật ký chỉnh sửa
    for entity in ["expenses", "capital_entries"] {
        let actions = money.app.audit_actions(entity).await;
        assert!(actions.contains(&"update".into()), "{entity} {actions:?}");
    }
    let missing = format!("{LEDGER}/{}", test_id(9));
    let body = entry(1, "contribution", "1000", json!({}));
    let status = money.send(Method::PUT, &missing, Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn loans_keep_their_own_balance_and_due_date(db: PgPool) {
    let money = Money::new(db).await;
    let today: chrono::NaiveDate =
        sqlx::query_scalar("SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date")
            .fetch_one(&money.app.db)
            .await
            .unwrap();
    let due = |days: i64| today + chrono::TimeDelta::days(days);
    let start = due(-100);
    let loan = |request: u8, party: &str, days: i64| {
        let more = json!({
            "party": party, "enteredOn": start, "dueOn": due(days), "annualRate": "8.5",
        });
        entry(request, "loan", "5000000", more)
    };
    money.add(LEDGER, loan(1, "Quá hạn", -1)).await;
    money.add(LEDGER, loan(2, "Sắp tới", 30)).await;
    money.add(LEDGER, loan(3, "Còn lâu", 31)).await;
    money.add(LEDGER, loan(4, "Trả hết", 5)).await;

    let loans = money.read(&format!("{LEDGER}/loans")).await;
    let find = |name: &str| {
        let loans = loans.as_array().unwrap();
        let loan = loans.iter().find(|loan| loan["party"] == name).unwrap();
        loan["id"].as_str().unwrap().to_string()
    };
    let pay = |request: u8, name: &str, amount: &str| {
        entry(
            request,
            "loan_repayment",
            amount,
            json!({ "loanId": find(name) }),
        )
    };
    money.add(LEDGER, pay(5, "Trả hết", "5000000")).await;
    money.add(LEDGER, pay(6, "Quá hạn", "2000000")).await;
    // Không trả quá số còn nợ, không gắn khoản vay vào loại khác
    let too_much = pay(7, "Quá hạn", "3000001");
    money.is_rejected(Method::POST, LEDGER, too_much).await;
    let wrong = entry(
        7,
        "loan_interest",
        "1000",
        json!({ "loanId": find("Quá hạn") }),
    );
    money.is_rejected(Method::POST, LEDGER, wrong).await;

    // Tổng quan nhắc khoản còn nợ và tới hạn trong 30 ngày
    let admin = money.ledger.on("overview.dashboard");
    let dashboard = money.app.get("/api/overview/dashboard", &admin).await.body;
    let due: Vec<_> = dashboard["loansDue"]
        .as_array()
        .unwrap()
        .iter()
        .map(|loan| {
            (
                loan["party"].as_str().unwrap(),
                loan["left"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(due, [("Quá hạn", "3000000.00"), ("Sắp tới", "5000000.00")]);
    assert_eq!(dashboard["loansDue"][0]["daysLeft"], -1);

    // Khoản đã có lần trả thì không xóa, không đổi loại, không hạ số vay dưới số đã trả
    let uri = format!("{LEDGER}/{}", find("Quá hạn"));
    let status = money.send(Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let other_kind = entry(1, "contribution", "5000000", json!({}));
    money.is_rejected(Method::PUT, &uri, other_kind).await;
    let too_small = entry(1, "loan", "1999999", json!({}));
    money.is_rejected(Method::PUT, &uri, too_small).await;
}

#[sqlx::test]
async fn payables_are_paid_in_parts(db: PgPool) {
    let money = Money::new(db).await;
    let payable = |request: u8, kind: &str| {
        json!({
            "requestId": test_id(request), "kind": kind, "party": "Ông B", "amount": "5000000",
            "incurredOn": "2026-12-01", "dueOn": "2027-02-01", "note": "Đất đồi 5",
        })
    };
    let payment = |request: u8, amount: &str| json!({ "requestId": test_id(request), "paidOn": "2026-12-10", "amount": amount });
    money.add(PAYABLES, payable(1, "land")).await;
    money.add(PAYABLES, payable(1, "land")).await;
    money.add(PAYABLES, payable(2, "other")).await;
    money
        .is_rejected(Method::POST, PAYABLES, payable(3, "supply"))
        .await;

    let rows = money.read(PAYABLES).await["items"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    let id = |kind: &str| {
        let rows = rows.as_array().unwrap();
        let row = rows.iter().find(|row| row["kind"] == kind).unwrap();
        row["id"].as_str().unwrap().to_string()
    };
    let (land, other) = (id("land"), id("other"));

    // Ghi nợ chưa phải là chi, chỉ lúc trả quỹ mới giảm
    assert_eq!(money.balances().await.0, 0.0);
    let land_payments = format!("{PAYABLES}/{land}/payments");
    money.add(&land_payments, payment(4, "2000000")).await;
    money.add(&land_payments, payment(4, "2000000")).await;
    let other_payments = format!("{PAYABLES}/{other}/payments");
    money.add(&other_payments, payment(5, "1000000")).await;
    assert_eq!(money.balances().await.0, -3e6);
    let too_much = payment(6, "3000001");
    money
        .is_rejected(Method::POST, &land_payments, too_much)
        .await;

    let month = money.read(&format!("{LEDGER}/month?{DECEMBER}")).await;
    assert_eq!(month["farmCost"], "1000000.00");
    let bought = json!({ "kind": "land_purchase", "amount": "2000000.00" });
    assert!(month["totals"].as_array().unwrap().contains(&bought));

    let uri = format!("{PAYABLES}/{land}");
    let status = money.send(Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let mut smaller = payable(1, "land");
    smaller["amount"] = json!("1999999");
    money.is_rejected(Method::PUT, &uri, smaller).await;

    // Xóa lần trả ở Sổ thu chi thì khoản nợ tăng lại
    let entries = money
        .read(&format!("{LEDGER}?{DECEMBER}&kind=land_purchase"))
        .await;
    let entry = entries["items"][0]["id"].as_str().unwrap();
    let status = money
        .send(Method::DELETE, &format!("{LEDGER}/{entry}"), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let status = money.send(Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test]
async fn supplies_on_credit_cost_once_and_leave_the_fund_when_paid(db: PgPool) {
    let money = Money::new(db).await;
    let stock = money.ledger.on("warehouse.stock");
    let send = |method: Method, path: &'static str, body: Value| {
        let (app, stock) = (&money.app, &stock);
        let uri = format!("/api/warehouse/stock{path}");
        async move { app.send(method, &uri, Some(stock), Some(body)).await }
    };
    let supply =
        json!({ "name": "Phân A", "category": "fertilizer", "unit": "kg", "isActive": true });
    let created = send(Method::POST, "/supplies", supply).await;
    assert!(created.status.is_success(), "{}", created.body);
    let supply_id: String =
        sqlx::query_scalar("SELECT id::text FROM supplies WHERE name = 'Phân A'")
            .fetch_one(&money.app.db)
            .await
            .unwrap();
    let receipt = |request: u8, more: Value| {
        let body = json!({
            "requestId": test_id(request), "supplyId": supply_id, "quantity": "10",
            "unitPrice": "20000", "movedOn": "2026-12-02",
        });
        with(body, more)
    };
    let credit = json!({ "paidFrom": "credit", "credit": { "seller": "Đại lý C", "dueOn": null } });
    let nameless = send(
        Method::POST,
        "/receipts",
        receipt(1, json!({ "paidFrom": "credit" })),
    )
    .await;
    assert_eq!(nameless.status, StatusCode::UNPROCESSABLE_ENTITY);
    for _ in 0..2 {
        let saved = send(Method::POST, "/receipts", receipt(1, credit.clone())).await;
        assert!(saved.status.is_success(), "{}", saved.body);
    }

    // Đã tính vào Chi phí nhưng tiền chưa ra khỏi quỹ
    let summary = format!("{EXPENSES}/summary?{DECEMBER}");
    let costs = money.app.get(&summary, &money.expenses).await.body;
    assert_eq!(costs["supplies"]["amount"], "200000");
    assert_eq!(money.balances().await.0, 0.0);
    let rows = money.read(PAYABLES).await["items"].clone();
    assert_eq!(rows[0]["party"], "Đại lý C");
    assert_eq!(rows[0]["left"], "200000.00");
    let id = rows[0]["id"].as_str().unwrap();
    let deleted = money
        .send(Method::DELETE, &format!("{PAYABLES}/{id}"), None)
        .await;
    assert_eq!(deleted, StatusCode::CONFLICT);

    // Trả người bán: quỹ giảm, chi phí không tăng lần nữa
    let payment = json!({ "requestId": test_id(2), "paidOn": "2026-12-20", "amount": "150000" });
    money
        .add(&format!("{PAYABLES}/{id}/payments"), payment)
        .await;
    assert_eq!(money.balances().await.0, -150_000.0);
    let costs = money.app.get(&summary, &money.expenses).await.body;
    assert_eq!(costs["supplies"]["amount"], "200000");

    // Đã trả một phần thì chưa hủy phiếu nhập được, xóa lần trả thì hủy được và hết nợ
    let movement: String =
        sqlx::query_scalar("SELECT id::text FROM stock_movements WHERE kind = 'receipt'")
            .fetch_one(&money.app.db)
            .await
            .unwrap();
    let reverse = format!("/api/warehouse/stock/movements/{movement}/reversal");
    let blocked = money
        .app
        .send(Method::POST, &reverse, Some(&stock), None)
        .await;
    assert_eq!(blocked.status, StatusCode::CONFLICT, "{}", blocked.body);
    let entries = money.read(&format!("{LEDGER}?{DECEMBER}")).await;
    let entry = entries["items"][0]["id"].as_str().unwrap();
    money
        .send(Method::DELETE, &format!("{LEDGER}/{entry}"), None)
        .await;
    let done = money
        .app
        .send(Method::POST, &reverse, Some(&stock), None)
        .await;
    assert!(done.status.is_success(), "{}", done.body);
    let left = money.read(PAYABLES).await;
    assert_eq!(left, json!({ "left": "0", "items": [] }));
    assert_eq!(money.balances().await.0, 0.0);
}

#[sqlx::test]
async fn workers_are_paid_in_parts(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["An"], "2026-12-14", "2026-12-16").await;
    let id = labor.work_id("2026-12-14", "An").await;
    let caller = labor.admin.on("labor.work-orders");
    let base = format!("/api/labor/work-orders/{id}");
    let send = |method: Method, path: &'static str, body: Value| {
        let (app, caller) = (&labor.app, &caller);
        let uri = format!("{base}{path}");
        async move {
            app.send(method, &uri, Some(caller), Some(body))
                .await
                .status
        }
    };
    let payment = |request: u8, amount: &str| json!({ "requestId": test_id(request), "paidOn": "2026-12-15", "amount": amount });
    let pricing = |amount: &str| json!({ "pricingMethod": "lump_sum", "amount": amount });

    // Chưa có tiền khoán thì chưa ứng được
    let status = send(Method::POST, "/payments", payment(2, "1000000")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let status = send(Method::PUT, "/pricing", pricing("5000000")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    for _ in 0..2 {
        let status = send(Method::POST, "/payments", payment(2, "1000000")).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let status = send(Method::POST, "/payments", payment(3, "4000001")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let status = send(Method::PUT, "/pricing", pricing("999999")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let report = format!("/api/finance/labor-costs?{DECEMBER}");
    let costs = caller.on("finance.labor-costs");
    let row = labor.app.get(&report, &costs).await.body["workers"][0].clone();
    assert_eq!(
        (&row["paidAmount"], &row["advanceAmount"], &row["isUnpaid"]),
        (&json!("1000000.00"), &json!("1000000.00"), &json!(false))
    );

    // Xong việc, trả thêm, rồi thanh toán phần còn lại có trừ tiền
    let done = json!({ "status": "done" });
    assert_eq!(send(Method::PUT, "/status", done).await, StatusCode::OK);
    let status = send(Method::POST, "/payments", payment(3, "1500000")).await;
    assert_eq!(status, StatusCode::CREATED);
    let detail = labor.app.get(&base, &caller).await.body;
    assert_eq!(detail["paidSoFar"], "2500000.00");
    assert_eq!(detail["leftAmount"], "2500000.00");
    let pay = |deduction: &str| {
        json!({
            "status": "paid", "deduction": deduction, "deductionReason": "Làm ẩu",
            "paidFrom": "cash",
        })
    };
    let status = send(Method::PUT, "/status", pay("2500001")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        send(Method::PUT, "/status", pay("500000")).await,
        StatusCode::OK
    );
    let detail = labor.app.get(&base, &caller).await.body;
    let left = detail["leftAmount"].as_str().unwrap();
    assert_eq!(left.parse::<f64>().unwrap(), 0.0);
    let payments = detail["payments"].as_array().unwrap();
    assert_eq!(payments.len(), 3);
    assert_eq!(payments[2]["amount"], "2000000.00");
    assert_eq!(payments[2]["paidFrom"], "cash");

    // Đã thanh toán thì khóa
    let status = send(Method::POST, "/payments", payment(9, "1000")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let one = format!("{base}/payments/{}", payments[0]["id"].as_str().unwrap());
    let removed = labor
        .app
        .send(Method::DELETE, &one, Some(&caller), None)
        .await;
    assert_eq!(removed.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn paying_all_that_is_left_closes_a_finished_job(db: PgPool) {
    let labor = Labor::new(db).await;
    labor.add(1, &["An"], "2026-12-14", "2026-12-16").await;
    let id = labor.work_id("2026-12-14", "An").await;
    let caller = labor.admin.on("labor.work-orders");
    let base = format!("/api/labor/work-orders/{id}");
    for (method, path, body) in [
        (
            Method::PUT,
            "/pricing",
            json!({ "pricingMethod": "lump_sum", "amount": "2000000" }),
        ),
        (Method::PUT, "/status", json!({ "status": "done" })),
        (
            Method::POST,
            "/payments",
            json!({ "requestId": test_id(2), "paidOn": "2026-12-20", "amount": "2000000" }),
        ),
    ] {
        let uri = format!("{base}{path}");
        let sent = labor
            .app
            .send(method, &uri, Some(&caller), Some(body))
            .await;
        assert!(sent.status.is_success(), "{uri} {}", sent.body);
    }
    let detail = labor.app.get(&base, &caller).await.body;
    assert_eq!(detail["status"], "paid");
    assert_eq!(detail["payments"].as_array().unwrap().len(), 1);
}

/// Một file sổ như Hy điền: tiêu đề ở dòng 4, dữ liệu từ dòng 5.
fn book(rows: &[(&str, &str, &str, &str, f64, &str, &str)]) -> String {
    let mut book = rust_xlsxwriter::Workbook::new();
    let sheet = book.add_worksheet();
    sheet.set_name("Sổ thu chi").unwrap();
    let day = rust_xlsxwriter::Format::new().set_num_format("dd/mm/yyyy");
    let heads = [
        "Ngày",
        "Loại",
        "Người, ngân hàng",
        "Nội dung",
        "Số tiền",
        "Tiền từ đâu",
        "Ai trả hộ (nếu có)",
    ];
    for (column, head) in (0..).zip(heads) {
        sheet.write(3, column, head).unwrap();
    }
    for (row, item) in (4..).zip(rows) {
        match rust_xlsxwriter::ExcelDateTime::parse_from_str(item.0) {
            Ok(date) => sheet.write_with_format(row, 0, &date, &day).unwrap(),
            Err(_) => sheet.write(row, 0, item.0).unwrap(),
        };
        for (column, text) in [
            (1, item.1),
            (2, item.2),
            (3, item.3),
            (5, item.5),
            (6, item.6),
        ] {
            sheet.write(row, column, text).unwrap();
        }
        sheet.write(row, 4, item.4).unwrap();
    }
    STANDARD.encode(book.save_to_buffer().unwrap())
}

#[sqlx::test]
async fn excel_book_is_imported_once(db: PgPool) {
    let money = Money::new(db).await;
    let import = format!("{LEDGER}/import");
    let preview = async |file: &str| {
        let uri = format!("{LEDGER}/import/preview");
        let body = Some(json!({ "file": file }));
        let response = money
            .app
            .send(Method::POST, &uri, Some(&money.ledger), body)
            .await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    };
    let statuses = |body: &Value| -> Vec<(u64, String)> {
        let rows = body["rows"].as_array().unwrap().iter();
        rows.map(|row| {
            (
                row["row"].as_u64().unwrap(),
                row["status"].as_str().unwrap().into(),
            )
        })
        .collect()
    };

    // Khoản đã ghi thẳng trong app: dòng Excel cùng ngày, cùng số tiền thì cảnh báo
    money.add(EXPENSES, expense(1, "300000", json!({}))).await;
    let december = [
        (
            "2026-12-01",
            "Góp vốn",
            "Người A",
            "Lần 1",
            9_000_000.0,
            "",
            "",
        ),
        (
            "02/12/2026",
            "Rút ngân hàng ra tiền mặt",
            "",
            "",
            2_000_000.0,
            "",
            "",
        ),
        (
            "2026-12-03",
            "Chi phí vườn",
            "",
            "Xăng",
            500_000.4,
            "Tiền mặt",
            "",
        ),
        (
            "2026-12-04",
            "Chi phí vườn",
            "",
            "Dây",
            100_000.0,
            "",
            "Bình",
        ),
        (
            "2026-12-06",
            "Chi phí vườn",
            "",
            "Ống béc",
            300_000.0,
            "",
            "",
        ),
        ("2999-01-01", "Góp vốn", "Người A", "", 5.0, "", ""),
        ("2026-12-07", "Góp", "Người A", "", 5.0, "", ""),
        // Hai dòng giống hệt nhau vẫn là hai khoản
        ("2026-12-08", "Chi phí vườn", "", "Cơm", 50_000.0, "", ""),
        ("2026-12-08", "Chi phí vườn", "", "Cơm", 50_000.0, "", ""),
    ];
    let file = book(&december);
    let body = preview(&file).await;
    let expected = [
        (5, "new"),
        (6, "new"),
        (7, "new"),
        (8, "new"),
        (9, "similar"),
        (10, "error"),
        (11, "error"),
        (12, "new"),
        (13, "new"),
    ];
    assert_eq!(
        statuses(&body),
        expected.map(|(row, status)| (row, status.into()))
    );
    // Xem trước không ghi gì
    assert_eq!(money.balances().await, (-300_000.0, 0.0, -300_000.0));

    // Chọn cả dòng lỗi thì không ghi dòng nào
    money
        .is_rejected(
            Method::POST,
            &import,
            json!({ "file": file, "rows": [5, 10] }),
        )
        .await;
    assert_eq!(money.balances().await.0, -300_000.0);

    // Lưu hai lần vẫn chỉ ghi một lần
    let chosen = json!({ "file": file, "rows": [5, 6, 7, 8, 12, 13] });
    money.add(&import, chosen.clone()).await;
    money.add(&import, chosen).await;
    let expected = (8_100_000.0, 1_500_000.0, 6_600_000.0);
    assert_eq!(money.balances().await, expected);

    // Tháng sau nạp lại cả file, có thêm một dòng: chỉ dòng đó là mới
    let mut january = december.to_vec();
    january.push((
        "2026-12-09",
        "Trả nợ gốc",
        "Người B",
        "",
        1_000_000.0,
        "",
        "",
    ));
    let body = preview(&book(&january)).await;
    assert_eq!(body["savedCount"], 6);
    let expected = [(9, "similar"), (10, "error"), (11, "error"), (14, "new")];
    assert_eq!(
        statuses(&body),
        expected.map(|(row, status)| (row, status.into()))
    );

    // Xóa trong app rồi thì nạp lại không sống dậy
    let entries = money.read(&format!("{LEDGER}?{DECEMBER}")).await;
    let gift = entries["items"].as_array().unwrap().iter();
    let id = gift
        .clone()
        .find(|item| item["kind"] == "contribution")
        .unwrap()["id"]
        .as_str();
    let uri = format!("{LEDGER}/{}", id.unwrap());
    assert_eq!(
        money.send(Method::DELETE, &uri, None).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(preview(&file).await["savedCount"], 6);

    let not_excel = json!({ "file": STANDARD.encode("abc") });
    money
        .is_rejected(Method::POST, &format!("{LEDGER}/import/preview"), not_excel)
        .await;
}

#[sqlx::test]
async fn book_hides_names_of_paid_people(db: PgPool) {
    let money = Money::new(db).await;
    let db = &money.app.db;
    sqlx::raw_sql(
        "INSERT INTO staff (name, position) VALUES ('Tâm', 'Bảo vệ'), ('Phúc', 'Bảo vệ');
         INSERT INTO staff_payments
             (staff_id, month, pay_method, pay_rate, worked_days, amount, paid_on, paid_by)
         SELECT s.id, '2026-11-01', 'monthly', 1, 1,
                CASE s.name WHEN 'Tâm' THEN 7000000 ELSE 8000000 END,
                CASE s.name WHEN 'Tâm' THEN '2026-12-03'::date ELSE '2026-12-07' END, u.id
         FROM staff s, users u;",
    )
    .execute(db)
    .await
    .unwrap();
    money
        .add(LEDGER, entry(1, "contribution", "20000000", json!({})))
        .await;
    let member = json!({ "paidFrom": "member", "payer": "Bình" });
    money.add(EXPENSES, expense(2, "400000", member)).await;

    // Quản trị thấy từng người. Tổng ngày không tính món trả hộ
    let salaries = format!("{LEDGER}?{DECEMBER}&kind=salary");
    let rows = money.read(&salaries).await["items"].clone();
    let names: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["party"])
        .collect();
    assert_eq!(names, ["Phúc", "Tâm"]);
    let days = money.day_totals().await;
    let total = |day: &str| days[day];
    assert_eq!(
        (
            total("2026-12-03"),
            total("2026-12-05"),
            total("2026-12-06")
        ),
        (-7e6, 20e6, 0.0)
    );
    let income = money
        .read(&format!("{LEDGER}?{DECEMBER}&direction=income"))
        .await;
    assert_eq!(income["items"].as_array().unwrap().len(), 1);

    // Cổ đông chỉ thấy một dòng tổng lương của tháng, không có tên
    let shareholder = money.app.create_user(&money.ledger, "0900000002").await;
    let view = common::rights(true, false, false, false);
    let permissions = json!({ "capital.ledger": view });
    money
        .app
        .create_group(&money.ledger, "Góp vốn", &[&shareholder], permissions)
        .await;
    let caller = money.app.caller("0900000002").await.on("capital.ledger");
    let rows = money.app.get(&salaries, &caller).await.body["items"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 1);
    assert_eq!(rows[0]["amount"], "15000000.00");
    assert_eq!(rows[0]["party"], "");
    assert_eq!(rows[0]["id"], json!(null));
}

#[sqlx::test]
async fn debt_page_needs_the_capital_right_for_loans(db: PgPool) {
    let money = Money::new(db).await;
    let user = money.app.create_user(&money.ledger, "0900000002").await;
    let view = common::rights(true, false, false, false);
    let permissions = json!({ "capital.payables": view });
    money
        .app
        .create_group(&money.ledger, "Trả tiền", &[&user], permissions)
        .await;
    let caller = money.app.caller("0900000002").await.on("capital.payables");
    for (uri, status) in [
        (PAYABLES, StatusCode::OK),
        ("/api/capital/ledger/loans", StatusCode::FORBIDDEN),
        ("/api/capital/ledger/summary", StatusCode::FORBIDDEN),
    ] {
        assert_eq!(money.app.get(uri, &caller).await.status, status, "{uri}");
        if status == StatusCode::FORBIDDEN {
            let admin = &money.payables;
            assert_eq!(money.app.get(uri, admin).await.status, StatusCode::OK);
        }
    }
}
