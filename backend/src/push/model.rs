use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PushStatus {
    /// Trình duyệt cần khóa này để đăng ký nhận tin
    pub public_key: String,
    /// Máy đang dùng đã bật chưa
    pub is_enabled: bool,
}

/// Đúng dạng `PushSubscription.toJSON()` của trình duyệt.
#[derive(Deserialize)]
pub struct SubscriptionInput {
    pub endpoint: String,
    pub keys: SubscriptionKeys,
}

#[derive(Deserialize)]
pub struct SubscriptionKeys {
    pub p256dh: String,
    pub auth: String,
}

pub struct Subscription {
    pub session_id: Uuid,
    pub endpoint: String,
    pub public_key: Vec<u8>,
    pub auth: Vec<u8>,
}
