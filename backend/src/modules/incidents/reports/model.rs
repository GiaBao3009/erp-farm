use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::photo::PhotoInput;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentFilter {
    /// `true` là đã xử lý, `false` là chưa. Trống là lấy hết
    pub is_resolved: Option<bool>,
}

pub struct IncidentRow {
    pub id: Uuid,
    pub description: String,
    pub hill_name: Option<String>,
    pub thumbnail: Option<Vec<u8>>,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub resolved_by_name: Option<String>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub resolution_note: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Incident {
    pub id: Uuid,
    pub description: String,
    /// Trống là chung cả vườn
    pub hill_name: Option<String>,
    /// JPEG dạng base64, đủ nhỏ để gửi kèm danh sách. Trống là không có ảnh
    pub thumbnail: Option<String>,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub resolved_by_name: Option<String>,
    /// Trống là chưa xử lý
    pub resolved_at: Option<DateTime<Utc>>,
    pub resolution_note: String,
}

/// Số sự cố chưa xử lý, hiện trên thẻ Sự cố.
#[derive(Debug, Serialize)]
pub struct OpenCount {
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub hill_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentInput {
    pub request_id: Uuid,
    pub description: String,
    pub plot_id: Option<Uuid>,
    pub photo: Option<PhotoInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolutionInput {
    pub is_resolved: bool,
    /// Đã sửa thế nào, chỉ dùng khi đánh dấu đã xử lý
    #[serde(default)]
    pub note: String,
}

/// Lịch sử chỉnh sửa chỉ ghi phần chữ, không ghi ảnh.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentSnapshot {
    pub description: String,
    pub plot_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub resolution_note: String,
}

/// Sự cố chưa xử lý, chỉ phần chữ cho pop-up Thông báo.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenIncident {
    pub id: Uuid,
    pub description: String,
    /// Trống là chung cả vườn
    pub hill_name: Option<String>,
}
