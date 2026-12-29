#![allow(dead_code)] // Mỗi file test là một crate riêng, không file nào dùng hết các hàm ở đây

use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use farm_erp_api::{
    app, auth,
    modules::{
        ai::assistant::client::GeminiClient,
        weather::forecast::client::{Location, WeatherClient},
    },
    push::client::PushClient,
    state::AppState,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub const ADMIN_PHONE: &str = "0900000001";
pub const PASSWORD: &str = "mat-khau-test";

pub struct TestApp {
    router: Router,
    pub db: PgPool,
}

pub struct TestResponse {
    pub status: StatusCode,
    pub body: Value,
    pub set_cookie: Option<String>,
}

/// Người gọi API: cookie đăng nhập và màn hình đang mở.
#[derive(Clone)]
pub struct Caller {
    pub cookie: String,
    pub screen: &'static str,
}

impl Caller {
    pub fn on(&self, screen: &'static str) -> Self {
        Self {
            cookie: self.cookie.clone(),
            screen,
        }
    }
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        // Test không gọi ra ngoài: chưa có khóa thì không có AI
        Self::with_ai(db, GeminiClient::new(None).unwrap())
    }

    pub fn with_ai(db: PgPool, ai: GeminiClient) -> Self {
        Self::with_clients(db, ai, PushClient::new(None).unwrap())
    }

    pub fn with_push(db: PgPool, push: PushClient) -> Self {
        Self::with_clients(db, GeminiClient::new(None).unwrap(), push)
    }

    fn with_clients(db: PgPool, ai: GeminiClient, push: PushClient) -> Self {
        let router = app(AppState {
            db: db.clone(),
            cookie_secure: true,
            // Tọa độ giả, chỉ dùng cho nút chỉ đường
            farm_location: Some(Location {
                latitude: 10.5,
                longitude: 106.25,
            }),
            // Khóa giả, chỉ để biết API có trả ra
            arcgis_api_key: Some("khoa-gia".into()),
            // Test không gọi ra ngoài: chưa có tọa độ thì không có thời tiết
            weather: Arc::new(WeatherClient::new(None, None).unwrap()),
            ai: Arc::new(ai),
            push: Arc::new(push),
        });
        Self { router, db }
    }

    /// Các lần thêm, sửa, xóa đã ghi vào `audit_logs` của một bảng, theo thứ tự.
    pub async fn audit_actions(&self, entity: &str) -> Vec<String> {
        sqlx::query_scalar("SELECT action FROM audit_logs WHERE entity = $1 ORDER BY id")
            .bind(entity)
            .fetch_all(&self.db)
            .await
            .unwrap()
    }

    pub async fn send(
        &self,
        method: Method,
        uri: &str,
        caller: Option<&Caller>,
        body: Option<Value>,
    ) -> TestResponse {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(caller) = caller {
            request = request
                .header(header::COOKIE, &caller.cookie)
                .header("x-screen-code", caller.screen);
        }
        let body = match body {
            Some(json) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };

        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let set_cookie = response
            .headers()
            .get(header::SET_COOKIE)
            .map(|value| value.to_str().unwrap().to_string());
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        TestResponse {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            set_cookie,
        }
    }

    pub async fn get(&self, uri: &str, caller: &Caller) -> TestResponse {
        self.send(Method::GET, uri, Some(caller), None).await
    }

    pub async fn login(&self, phone: &str, password: &str) -> TestResponse {
        let body = json!({ "phone": phone, "password": password });
        self.send(Method::POST, "/api/auth/login", None, Some(body))
            .await
    }

    /// Đăng nhập, trả về người gọi. Báo lỗi nếu không vào được.
    pub async fn caller(&self, phone: &str) -> Caller {
        let response = self.login(phone, PASSWORD).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        let cookie = response.set_cookie.unwrap();
        Caller {
            cookie: cookie.split(';').next().unwrap().to_string(),
            screen: "",
        }
    }

    /// Quản trị đã đổi mật khẩu lần đầu, dùng được mọi chức năng.
    pub async fn admin(&self) -> Caller {
        auth::service::create_first_admin(&self.db, ADMIN_PHONE, PASSWORD.into())
            .await
            .unwrap();
        self.skip_password_change(ADMIN_PHONE).await;
        self.caller(ADMIN_PHONE).await
    }

    /// Tạo người dùng qua API, trả về id.
    pub async fn create_user(&self, admin: &Caller, phone: &str) -> String {
        let body = json!({ "phone": phone, "fullName": phone, "password": PASSWORD });
        let response = self
            .send(
                Method::POST,
                "/api/settings/users",
                Some(&admin.on("settings.users")),
                Some(body),
            )
            .await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
        self.skip_password_change(phone).await;
        response.body["id"].as_str().unwrap().to_string()
    }

    /// Tạo nhóm quyền qua API, trả về id.
    pub async fn create_group(
        &self,
        admin: &Caller,
        name: &str,
        user_ids: &[&str],
        permissions: Value,
    ) -> String {
        let body = json!({ "name": name, "userIds": user_ids, "permissions": permissions });
        let response = self
            .send(
                Method::POST,
                "/api/settings/permission-groups",
                Some(&admin.on("settings.permission-groups")),
                Some(body),
            )
            .await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
        response.body["id"].as_str().unwrap().to_string()
    }

    async fn skip_password_change(&self, phone: &str) {
        sqlx::query("UPDATE users SET must_change_password = FALSE WHERE phone = $1")
            .bind(phone)
            .execute(&self.db)
            .await
            .unwrap();
    }
}

pub fn rights(view: bool, create: bool, update: bool, delete: bool) -> Value {
    json!({ "view": view, "create": create, "update": update, "delete": delete })
}

pub fn test_id(number: u8) -> String {
    format!("0b7f3c1e-58f5-4d0c-9a51-0f7f0d3f1a{number:02x}")
}

/// Màn hình Chấm công: thêm người vào danh sách ngày, đọc danh sách, điểm danh.
pub struct Labor {
    pub app: TestApp,
    pub admin: Caller,
    pub plot_id: String,
}

impl Labor {
    pub async fn new(db: PgPool) -> Self {
        let app = TestApp::new(db);
        let admin = app.admin().await.on("labor.attendance");
        let options = app.get("/api/labor/attendance/options", &admin).await;
        assert_eq!(options.status, StatusCode::OK, "{}", options.body);
        let plot_id = options.body["plots"][0]["id"].as_str().unwrap().into();
        Self {
            app,
            admin,
            plot_id,
        }
    }

    pub async fn send(&self, method: Method, path: &str, body: Value) -> TestResponse {
        let uri = format!("/api/labor/attendance{path}");
        self.app
            .send(method, &uri, Some(&self.admin), Some(body))
            .await
    }

    /// Cắt cỏ, mỗi tên là một người. `first_id` là mã gửi của người đầu tiên.
    pub fn task(&self, first_id: u8, names: &[&str], start: &str, end: &str) -> Value {
        let workers: Vec<_> = (first_id..)
            .zip(names)
            .map(|(number, name)| json!({ "requestId": test_id(number), "workerName": name }))
            .collect();
        json!({
            "workers": workers,
            "taskName": " Cắt cỏ ",
            "taskKind": "mowing",
            "plotId": self.plot_id,
            "startDate": start,
            "endDate": end,
        })
    }

    pub async fn add(&self, first_id: u8, names: &[&str], start: &str, end: &str) {
        let body = self.task(first_id, names, start, end);
        let created = self.send(Method::POST, "", body).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }

    pub async fn day(&self, date: &str) -> Vec<Value> {
        let uri = format!("/api/labor/attendance?date={date}");
        let response = self.app.get(&uri, &self.admin).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body.as_array().unwrap().clone()
    }

    pub async fn names(&self, date: &str) -> Vec<String> {
        let day = self.day(date).await;
        day.iter()
            .map(|item| item["workerName"].as_str().unwrap().into())
            .collect()
    }

    /// Mã việc của một người trong ngày.
    pub async fn work_id(&self, date: &str, name: &str) -> String {
        let day = self.day(date).await;
        let item = day.iter().find(|item| item["workerName"] == name).unwrap();
        item["id"].as_str().unwrap().into()
    }
}
