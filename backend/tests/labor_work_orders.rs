mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use common::{Caller, Labor, TestResponse, rights};

const START: &str = "2026-12-14";
const END: &str = "2026-12-16";

/// 3 người cắt cỏ từ ngày 14 tới 16, chưa có tiền.
struct Setup {
    labor: Labor,
    director: Caller,
}

async fn setup(db: PgPool) -> Setup {
    let labor = Labor::new(db).await;
    labor.add(1, &["An", "Bình", "Tuấn"], START, END).await;
    let director = labor.admin.on("labor.work-orders");
    Setup { labor, director }
}

impl Setup {
    async fn id(&self, name: &str) -> String {
        self.labor.work_id(START, name).await
    }

    async fn get(&self, path: &str) -> Value {
        let uri = format!("/api/labor/work-orders{path}");
        let response = self.labor.app.get(&uri, &self.director).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    }

    async fn put(&self, path: &str, body: Value) -> TestResponse {
        let uri = format!("/api/labor/work-orders{path}");
        let caller = Some(&self.director);
        self.labor
            .app
            .send(Method::PUT, &uri, caller, Some(body))
            .await
    }

    async fn set_amount(&self, id: &str, amount: &str) {
        let body = json!({ "pricingMethod": "lump_sum", "amount": amount });
        let response = self.put(&format!("/{id}/pricing"), body).await;
        assert_eq!(response.status, StatusCode::NO_CONTENT, "{}", response.body);
    }

    async fn set_status(&self, id: &str, status: &str) -> TestResponse {
        self.put(&format!("/{id}/status"), json!({ "status": status }))
            .await
    }
}

#[sqlx::test]
async fn each_person_has_their_own_amount(db: PgPool) {
    let setup = setup(db).await;
    let tuan = setup.id("Tuấn").await;

    let order = setup.get(&format!("/{tuan}")).await;
    assert_eq!(order["amount"], Value::Null);
    assert_eq!(order["paidAmount"], Value::Null);
    assert_eq!(order["sameUnpricedWorkers"], json!(["An", "Bình"]));

    // Ghi riêng cho Tuấn thì An, Bình chưa có tiền
    setup.set_amount(&tuan, "2000000").await;
    assert_eq!(setup.get(&format!("/{tuan}")).await["amount"], "2000000.00");
    let unpriced = setup.get("?unpriced=true").await;
    assert_eq!(unpriced["items"].as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn one_amount_can_be_copied_to_the_same_work(db: PgPool) {
    let setup = setup(db).await;
    // Khác ngày thì không phải cùng việc
    setup.labor.add(9, &["Dũng"], START, START).await;
    setup.set_amount(&setup.id("An").await, "1500000").await;

    let body = json!({ "pricingMethod": "lump_sum", "amount": "2000000", "applyToSame": true });
    let path = format!("/{}/pricing", setup.id("Tuấn").await);
    assert_eq!(setup.put(&path, body).await.status, StatusCode::NO_CONTENT);

    // Mỗi người được đúng số đó, không chia ra. An đã có tiền thì giữ nguyên
    for (name, amount) in [
        ("Tuấn", json!("2000000.00")),
        ("Bình", json!("2000000.00")),
        ("An", json!("1500000.00")),
        ("Dũng", Value::Null),
    ] {
        let order = setup.get(&format!("/{}", setup.id(name).await)).await;
        assert_eq!(order["amount"], amount, "{name}");
    }
}

#[sqlx::test]
async fn amount_is_calculated_by_the_server(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await;
    let path = format!("/{id}/pricing");
    let body = json!({
        "pricingMethod": "area", "quantity": "0.35", "unitPrice": "1234567",
        "amount": "1", // Số client gửi bị bỏ qua
    });
    setup.put(&path, body).await;
    let order = setup.get(&format!("/{id}")).await;
    assert_eq!(order["amount"], "432098.00");
    assert_eq!(order["unit"], "ha");

    for body in [
        json!({ "pricingMethod": "lump_sum", "amount": "0" }),
        json!({ "pricingMethod": "lump_sum" }),
        json!({ "pricingMethod": "quantity", "quantity": "2", "unitPrice": "1000" }),
    ] {
        let response = setup.put(&path, body).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[sqlx::test]
async fn paid_order_is_locked(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await;

    // Chưa xong, hoặc xong mà chưa có tiền thì chưa trả được
    for status in ["in_progress", "done"] {
        setup.set_status(&id, status).await;
        let early = setup.set_status(&id, "paid").await;
        assert_eq!(early.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Bấm nhầm xong thì quay lại được
    let reopened = setup.set_status(&id, "in_progress").await;
    assert_eq!(reopened.body["doneAt"], Value::Null);

    // Trả rồi thì khóa hết, kể cả từ màn hình của tổ trưởng
    setup.set_amount(&id, "2000000").await;
    setup.set_status(&id, "done").await;
    let paid = setup.set_status(&id, "paid").await;
    assert_eq!(paid.status, StatusCode::OK, "{}", paid.body);
    assert_eq!(paid.body["paidAmount"], "2000000.00");

    let labor = &setup.labor;
    let pricing = json!({ "pricingMethod": "lump_sum", "amount": "1" });
    let task = labor.task(1, &[], START, END);
    let path = format!("/{id}");
    for response in [
        setup.put(&format!("/{id}/pricing"), pricing).await,
        setup.set_status(&id, "done").await,
        labor.send(Method::PUT, &path, task).await,
        labor
            .send(
                Method::PUT,
                &format!("/{id}/done"),
                json!({ "isDone": false }),
            )
            .await,
        labor.send(Method::DELETE, &path, Value::Null).await,
    ] {
        assert_eq!(response.status, StatusCode::CONFLICT, "{}", response.body);
    }
}

#[sqlx::test]
async fn late_order_can_be_paid_with_a_deduction(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await; // Hạn 16/12/2026
    setup.set_amount(&id, "2000000").await;
    setup.set_status(&id, "done").await;

    // Trễ hay không tính theo ngày Việt Nam lúc bấm xong: 23:59 ngày 16 chưa trễ, 0:00 ngày 17 là trễ
    for (done_at, is_late) in [
        ("2026-12-16T16:59:00Z", false),
        ("2026-12-16T17:00:00Z", true),
    ] {
        sqlx::query("UPDATE work_orders SET done_at = $1::timestamptz WHERE status = 'done'")
            .bind(done_at)
            .execute(&setup.labor.app.db)
            .await
            .unwrap();
        let order = setup.get(&format!("/{id}")).await;
        assert_eq!(order["isLate"], is_late, "{done_at}");
        assert_eq!(order["paidAmount"], "2000000.00"); // App không tự trừ
    }

    // Trừ quá tiền khoán, số không hợp lệ, thiếu lý do thì không cho trả
    let path = format!("/{id}/status");
    let pay = |deduction: &str, reason: &str| json!({ "status": "paid", "deduction": deduction, "deductionReason": reason });
    for body in [
        pay("2000001", "Trễ hạn"),
        pay("-1", "Trễ hạn"),
        pay("100000", "  "),
    ] {
        let response = setup.put(&path, body).await;
        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let paid = setup.put(&path, pay("100000", " Trễ hạn 1 ngày ")).await;
    assert_eq!(paid.status, StatusCode::OK, "{}", paid.body);
    assert_eq!(paid.body["amount"], "2000000.00");
    assert_eq!(paid.body["deduction"], "100000.00");
    assert_eq!(paid.body["deductionReason"], "Trễ hạn 1 ngày");
    assert_eq!(paid.body["paidAmount"], "1900000.00");
}

#[sqlx::test]
async fn list_filters_by_status_and_pages(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await;
    setup.set_status(&id, "done").await;

    let done = setup.get("?status=done").await;
    assert_eq!(done["items"].as_array().unwrap().len(), 1);
    assert_eq!(done["items"][0]["id"], json!(id));
    let page_1 = setup.get("?pageSize=2").await;
    let page_2 = setup.get("?pageSize=2&page=2").await;
    assert_eq!(page_1["items"].as_array().unwrap().len(), 2);
    assert_eq!(page_1["hasMore"], true);
    assert_eq!(page_2["items"].as_array().unwrap().len(), 1);
    assert_eq!(page_2["hasMore"], false);
}

#[sqlx::test]
async fn wages_tab_adds_up_what_is_still_owed(db: PgPool) {
    let setup = setup(db).await;
    let (an, binh) = (setup.id("An").await, setup.id("Bình").await);
    setup.set_amount(&an, "2000000").await;
    setup.set_amount(&binh, "500000").await;

    // Việc chưa xong thì chưa phải trả
    let wages = setup.get("/wages").await;
    assert_eq!(wages["dueTotal"], "0");
    assert_eq!(wages["jobs"]["doingCount"], 2);
    assert_eq!(wages["jobs"]["unpricedCount"], 1);

    // Tiền hiện cạnh từng người ở trang Chấm công, xong hôm nay vẫn còn
    setup.set_status(&an, "done").await;
    let amounts = setup.get("/open-amounts").await;
    let amount_of = |id: &str| {
        let items = amounts.as_array().unwrap();
        items.iter().find(|item| item["id"] == id).unwrap()["amount"].clone()
    };
    assert_eq!(amounts.as_array().unwrap().len(), 3);
    assert_eq!(amount_of(&an), "2000000.00");

    let wages = setup.get("/wages").await;
    assert_eq!(wages["dueTotal"], "2000000.00");
    assert_eq!(wages["jobs"]["dueCount"], 1);
    assert_eq!(
        setup.get("?status=in_progress&priced=true").await["items"][0]["id"],
        json!(binh)
    );

    // Trả xong thì hết nợ, số đã trả trong tháng tăng
    setup.set_status(&an, "paid").await;
    let wages = setup.get("/wages").await;
    assert_eq!(wages["dueTotal"], "0");
    assert_eq!(wages["paidThisMonth"], "2000000.00");
}

#[sqlx::test]
async fn changes_are_audited(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await;
    setup.set_amount(&id, "2000000").await;
    setup.set_amount(&id, "2500000").await;
    let deleted = setup
        .labor
        .send(Method::DELETE, &format!("/{id}"), Value::Null)
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);

    let logs: Vec<(String, Option<Value>, Option<Value>)> = sqlx::query_as(
        "SELECT action, before_data, after_data FROM audit_logs
         WHERE entity = 'work_orders' AND entity_id = $1::uuid ORDER BY id",
    )
    .bind(&id)
    .fetch_all(&setup.labor.app.db)
    .await
    .unwrap();
    let actions: Vec<_> = logs.iter().map(|log| log.0.as_str()).collect();
    assert_eq!(actions, ["create", "update", "update", "delete"]);
    assert_eq!(logs[2].1.as_ref().unwrap()["amount"], "2000000.00");
    assert_eq!(logs[2].2.as_ref().unwrap()["amount"], "2500000.00");
}

#[sqlx::test]
async fn viewer_cannot_change_the_money(db: PgPool) {
    let setup = setup(db).await;
    let id = setup.id("Tuấn").await;
    let app = &setup.labor.app;
    let viewer_id = app.create_user(&setup.director, "0911111111").await;
    let rights = json!({ "labor.work-orders": rights(true, false, false, false) });
    app.create_group(&setup.director, "Chỉ xem", &[&viewer_id], rights)
        .await;
    let viewer = app.caller("0911111111").await.on("labor.work-orders");

    let list = app.get("/api/labor/work-orders", &viewer).await;
    assert_eq!(list.status, StatusCode::OK);
    for (path, body) in [
        (
            "pricing",
            json!({ "pricingMethod": "lump_sum", "amount": "1" }),
        ),
        ("status", json!({ "status": "done" })),
    ] {
        let uri = format!("/api/labor/work-orders/{id}/{path}");
        let response = app.send(Method::PUT, &uri, Some(&viewer), Some(body)).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN, "{uri}");
    }
}

/// Việc ghi theo kiểu cũ (một tổ trưởng nhận cả khoản) phải còn nguyên sau khi đổi kiểu.
#[sqlx::test(migrations = false)]
async fn old_orders_survive_the_migration(db: PgPool) {
    let all = sqlx::migrate!();
    let split = 20_261_227_140_000;
    for migration in all.iter().filter(|item| item.version < split) {
        sqlx::raw_sql(migration.sql.clone())
            .execute(&db)
            .await
            .unwrap();
    }
    sqlx::raw_sql(
        "INSERT INTO users (phone, full_name, password_hash) VALUES ('0900000001', 'Chú Ba', 'x');
         INSERT INTO work_orders (request_id, task_name, plot_id, leader_id, worker_count,
                                  start_date, end_date, pricing_method, amount, created_by)
         SELECT uuidv7(), 'cắt cỏ', p.id, u.id, 1, '2026-12-22', '2026-12-30',
                'lump_sum', 2000000, u.id
         FROM users u, (SELECT id FROM plots LIMIT 1) p;",
    )
    .execute(&db)
    .await
    .unwrap();

    for migration in all.iter().filter(|item| item.version >= split) {
        sqlx::raw_sql(migration.sql.clone())
            .execute(&db)
            .await
            .unwrap();
    }

    let saved: (String, String, String) = sqlx::query_as(
        "SELECT w.name, o.task_name, o.amount::text
         FROM work_orders o JOIN workers w ON w.id = o.worker_id",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(
        saved,
        ("Chú Ba".into(), "cắt cỏ".into(), "2000000.00".into())
    );
}
