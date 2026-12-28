use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosisFilter {
    /// Chỉ lấy ảnh chụp trong chừng này ngày gần đây. Trống là lấy hết
    pub days: Option<i32>,
}

pub struct DiagnosisRow {
    pub id: Uuid,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub note: String,
    pub thumbnail: Vec<u8>,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub id: Uuid,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub note: String,
    /// JPEG dạng base64, đủ nhỏ để gửi kèm danh sách
    pub thumbnail: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub name: String,
    pub hill_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosisInput {
    pub request_id: Uuid,
    pub plot_id: Option<Uuid>,
    #[serde(default)]
    pub note: String,
    /// JPEG dạng base64
    pub photo: String,
    pub thumbnail: String,
}

pub struct NewDiagnosis {
    pub request_id: Uuid,
    pub plot_id: Option<Uuid>,
    pub note: String,
    pub photo: Vec<u8>,
    pub thumbnail: Vec<u8>,
}

/// Nhật ký chỉnh sửa chỉ ghi phần chữ, không ghi ảnh.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosisSnapshot {
    pub plot_id: Option<Uuid>,
    pub note: String,
    pub created_at: DateTime<Utc>,
}
