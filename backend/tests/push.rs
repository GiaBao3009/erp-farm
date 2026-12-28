//! Tin sự cố gửi về điện thoại. Test dựng một máy chủ giả thay cho hãng điện thoại.
mod common;

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, Method, StatusCode},
    routing::post,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use farm_erp_api::push::client::PushClient;
use ring::{
    agreement::{ECDH_P256, EphemeralPrivateKey},
    rand::SystemRandom,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    time::timeout,
};

use common::{Caller, TestApp, rights, test_id};

const PUSH: &str = "/api/push";
const MANAGER: &str = "0900000002";
const WORKER: &str = "0900000003";

/// Máy chủ giả của hãng điện thoại: máy tên `gone` là đã gỡ app.
async fn receive(
    State(sent): State<UnboundedSender<String>>,
    Path(phone): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    assert_eq!(headers["content-encoding"], "aes128gcm");
    assert!(
        headers["authorization"]
            .to_str()
            .unwrap()
            .starts_with("vapid t=")
    );
    assert!(body.len() > 103);
    let status = match phone.as_str() {
        "gone" => StatusCode::GONE,
        _ => StatusCode::CREATED,
    };
    sent.send(phone).unwrap();
    status
}

struct Phones {
    app: Arc<TestApp>,
    admin: Caller,
    manager: Caller,
    origin: String,
    received: UnboundedReceiver<String>,
}

impl Phones {
    /// Quản trị, một quản lý xem được sự cố và một thợ không xem được.
    async fn new(db: PgPool) -> Self {
        let (sender, received) = unbounded_channel();
        let router = Router::new()
            .route("/{phone}", post(receive))
            .with_state(sender);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });

        let app = TestApp::with_push(db, PushClient::with_test_origin(&origin).unwrap());
        let admin = app.admin().await;
        let manager = app.create_user(&admin, MANAGER).await;
        app.create_user(&admin, WORKER).await;
        let permissions = json!({ "incidents.reports": rights(true, true, false, false) });
        app.create_group(&admin, "Quản lý", &[&manager], permissions)
            .await;
        let manager = app.caller(MANAGER).await;
        Self {
            app: Arc::new(app),
            admin,
            manager,
            origin,
            received,
        }
    }

    fn subscription(&self, phone: &str) -> Value {
        let key = EphemeralPrivateKey::generate(&ECDH_P256, &SystemRandom::new()).unwrap();
        json!({
            "endpoint": format!("{}/{phone}", self.origin),
            "expirationTime": null,
            "keys": {
                "p256dh": URL_SAFE_NO_PAD.encode(key.compute_public_key().unwrap()),
                "auth": URL_SAFE_NO_PAD.encode([1; 16]),
            },
        })
    }

    async fn enable(&self, caller: &Caller, phone: &str) -> StatusCode {
        let body = Some(self.subscription(phone));
        self.app
            .send(Method::PUT, PUSH, Some(caller), body)
            .await
            .status
    }

    async fn is_enabled(&self, caller: &Caller) -> bool {
        let status = self.app.get(PUSH, caller).await;
        assert_eq!(status.status, StatusCode::OK, "{}", status.body);
        status.body["isEnabled"].as_bool().unwrap()
    }

    async fn report(&self, caller: &Caller, request: u8) {
        let body = json!({
            "requestId": test_id(request), "description": "Vỡ ống tưới", "plotId": null,
            "photo": null,
        });
        let caller = caller.on("incidents.reports");
        let created = self
            .app
            .send(
                Method::POST,
                "/api/incidents/reports",
                Some(&caller),
                Some(body),
            )
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    }

    async fn next(&mut self) -> String {
        timeout(Duration::from_secs(5), self.received.recv())
            .await
            .unwrap()
            .unwrap()
    }

    async fn assert_silent(&mut self) {
        let next = timeout(Duration::from_millis(300), self.received.recv()).await;
        assert!(next.is_err(), "{next:?}");
    }
}

#[sqlx::test]
async fn new_incident_reaches_other_viewers_once(db: PgPool) {
    let mut phones = Phones::new(db).await;
    assert!(!phones.is_enabled(&phones.admin).await);
    assert_eq!(
        phones.enable(&phones.admin, "admin").await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        phones.enable(&phones.manager, "manager").await,
        StatusCode::NO_CONTENT
    );
    assert!(phones.is_enabled(&phones.admin).await);

    // Người báo không nhận lại tin của mình, gửi lại do mất sóng thì không báo hai lần
    phones.report(&phones.manager, 1).await;
    assert_eq!(phones.next().await, "admin");
    phones.report(&phones.manager, 1).await;
    phones.assert_silent().await;

    // Tắt thì thôi
    let off = phones
        .app
        .send(Method::DELETE, PUSH, Some(&phones.admin), None)
        .await;
    assert_eq!(off.status, StatusCode::NO_CONTENT);
    assert!(!phones.is_enabled(&phones.admin).await);
    phones.report(&phones.manager, 2).await;
    phones.assert_silent().await;
}

#[sqlx::test]
async fn phone_stops_after_logout_or_uninstall(db: PgPool) {
    let mut phones = Phones::new(db).await;
    phones.enable(&phones.admin, "gone").await;
    phones.report(&phones.manager, 1).await;
    assert_eq!(phones.next().await, "gone");
    phones.assert_silent().await;
    assert!(!phones.is_enabled(&phones.admin).await);

    phones.enable(&phones.manager, "manager").await;
    phones
        .app
        .send(
            Method::POST,
            "/api/auth/logout",
            Some(&phones.manager),
            None,
        )
        .await;
    phones.report(&phones.admin, 2).await;
    phones.assert_silent().await;
}

#[sqlx::test]
async fn one_phone_only_follows_the_last_login(db: PgPool) {
    let phones = Phones::new(db).await;
    phones.enable(&phones.admin, "shared").await;
    phones.enable(&phones.manager, "shared").await;
    assert!(!phones.is_enabled(&phones.admin).await);
    assert!(phones.is_enabled(&phones.manager).await);
}

#[sqlx::test]
async fn only_viewers_and_real_phones_can_enable(db: PgPool) {
    let phones = Phones::new(db).await;
    let worker = phones.app.caller(WORKER).await;
    assert_eq!(
        phones.enable(&worker, "worker").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        phones.app.get(PUSH, &worker).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        phones.app.send(Method::GET, PUSH, None, None).await.status,
        StatusCode::UNAUTHORIZED
    );

    let mut inside = phones.subscription("admin");
    inside["endpoint"] = "http://127.0.0.1:1/".into();
    let mut short_key = phones.subscription("admin");
    short_key["keys"]["auth"] = "AAAA".into();
    for body in [inside, short_key] {
        let response = phones
            .app
            .send(Method::PUT, PUSH, Some(&phones.admin), Some(body))
            .await;
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            response.body
        );
    }
}
