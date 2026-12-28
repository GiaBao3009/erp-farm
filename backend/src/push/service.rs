use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    client::Delivery,
    crypto::{AUTH_LEN, PUBLIC_KEY_LEN, SigningKey},
    model::{PushStatus, Subscription, SubscriptionInput},
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, INCIDENTS_REPORTS},
    },
    error::AppError,
    state::AppState,
};

const BODY_CHARS: usize = 160;

/// Tin hiện trên điện thoại.
pub struct Message {
    pub title: String,
    pub body: String,
    /// Trang mở ra khi bấm vào tin
    pub url: &'static str,
}

pub async fn status(
    db: &PgPool,
    user: &CurrentUser,
    session_id: Uuid,
) -> Result<PushStatus, AppError> {
    check_permission(user)?;
    Ok(PushStatus {
        public_key: load_key(db).await?.public_key(),
        is_enabled: repo::is_enabled(db, session_id).await?,
    })
}

pub async fn enable(
    state: &AppState,
    user: &CurrentUser,
    session_id: Uuid,
    input: SubscriptionInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    check_permission(user)?;
    let invalid = || AppError::validation("Điện thoại này không nhận được tin");
    if input.endpoint.len() > 2000 || !state.push.accepts(&input.endpoint) {
        return Err(invalid());
    }
    let decode = |text: &str, length: usize| {
        URL_SAFE_NO_PAD
            .decode(text.trim_end_matches('='))
            .ok()
            .filter(|bytes| bytes.len() == length)
            .ok_or_else(invalid)
    };
    let subscription = Subscription {
        session_id,
        public_key: decode(&input.keys.p256dh, PUBLIC_KEY_LEN)?,
        auth: decode(&input.keys.auth, AUTH_LEN)?,
        endpoint: input.endpoint,
    };

    // Bước 2: Lưu, thay lần bật trước của máy này
    let mut tx = state.db.begin().await?;
    repo::delete_endpoint(&mut *tx, &subscription.endpoint).await?;
    repo::upsert(&mut *tx, &subscription).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn disable(db: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    Ok(repo::delete(db, session_id).await?)
}

/// Báo sự cố cho người xem được sổ Sự cố, trừ người vừa báo.
/// Chạy nền: không gửi được tin thì sự cố vẫn đã lưu.
pub fn notify_incident(state: &AppState, reporter_id: Uuid, message: Message) {
    let state = state.clone();
    tokio::spawn(async move {
        if let Err(error) = send_all(&state, reporter_id, &message).await {
            tracing::warn!(%error, "push error");
        }
    });
}

async fn send_all(state: &AppState, reporter_id: Uuid, message: &Message) -> Result<(), AppError> {
    let phones = repo::list_viewers(&state.db, INCIDENTS_REPORTS.code, reporter_id).await?;
    if phones.is_empty() {
        return Ok(());
    }
    let key = load_key(&state.db).await?;
    let body = payload(message);
    for phone in &phones {
        match state.push.send(&key, phone, &body).await {
            Ok(Delivery::Sent) => {}
            Ok(Delivery::Gone) => repo::delete_endpoint(&state.db, &phone.endpoint).await?,
            Err(error) => tracing::warn!(%error, "push error"),
        }
    }
    Ok(())
}

/// Dạng mà `ngsw-worker.js` của Angular đọc được.
fn payload(message: &Message) -> Vec<u8> {
    let mut body: String = message.body.chars().take(BODY_CHARS).collect();
    if body.len() < message.body.len() {
        body.push('…');
    }
    json!({
        "notification": {
            "title": message.title,
            "body": body,
            "icon": "/icons/icon-192x192.png",
            "data": {
                "onActionClick": {
                    "default": { "operation": "navigateLastFocusedOrOpen", "url": message.url },
                },
            },
        },
    })
    .to_string()
    .into_bytes()
}

fn check_permission(user: &CurrentUser) -> Result<(), AppError> {
    if user.must_change_password {
        return Err(AppError::PasswordChangeRequired);
    }
    if !user
        .permissions
        .allows(INCIDENTS_REPORTS.code, Action::View)
    {
        return Err(AppError::Forbidden("Bạn không có quyền xem sự cố"));
    }
    Ok(())
}

/// Lần đầu dùng thì tạo khóa. Hai máy cùng bật một lúc vẫn ra một khóa.
async fn load_key(db: &PgPool) -> Result<SigningKey, AppError> {
    let internal = |_| AppError::Internal("push: signing key".into());
    let saved = match repo::find_key(db).await? {
        Some(saved) => saved,
        None => {
            repo::insert_key(db, &SigningKey::generate().map_err(internal)?).await?;
            repo::find_key(db)
                .await?
                .ok_or_else(|| AppError::Internal("push: no signing key".into()))?
        }
    };
    SigningKey::read(&saved).map_err(internal)
}
