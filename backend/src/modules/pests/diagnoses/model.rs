use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosisFilter {
    /// Chỉ lấy ảnh chụp trong chừng này ngày gần đây. Trống là lấy hết
    pub days: Option<i32>,
    pub state: Option<DiagnosisState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosisState {
    /// Chưa biết bệnh thật, kể cả đã xem mà chưa rõ
    Waiting,
    /// Đã rõ bệnh
    Known,
}

pub struct DiagnosisRow {
    pub id: Uuid,
    pub hill_id: Option<Uuid>,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub note: String,
    pub thumbnail: Vec<u8>,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub is_asked: bool,
    pub sample_count: i32,
    pub disease: String,
    pub is_unsure: bool,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<DateTime<Utc>>,
    pub outcome: Option<Outcome>,
    pub treatments: Vec<String>,
    pub outcome_note: String,
    pub medicine_group: String,
}

/// Cây ra sao sau khi xử lý.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Outcome {
    /// Khỏi
    Cured,
    /// Có đỡ
    Better,
    /// Không đỡ
    NotBetter,
}

/// Kết quả xử lý. `group` là `none` (không dùng thuốc), `other` (nhóm khác) hoặc mã IRAC, FRAC.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Treatment {
    pub outcome: Outcome,
    pub steps: Vec<String>,
    #[serde(default)]
    pub note: String,
    pub group: String,
}

pub struct SuccessRow {
    pub id: Uuid,
    pub hill_name: Option<String>,
    pub sign: String,
    pub thumbnail: Vec<u8>,
    pub created_at: DateTime<Utc>,
    pub disease: String,
    pub outcome: Outcome,
    pub treatments: Vec<String>,
    pub outcome_note: String,
    pub medicine_group: String,
}

/// Một lần xử lý có kết quả, để Thư viện hiện "Vườn mình đã làm".
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Success {
    pub id: Uuid,
    pub hill_name: Option<String>,
    /// Dấu hiệu ghi lúc chụp
    pub sign: String,
    pub thumbnail: String,
    pub created_at: DateTime<Utc>,
    pub disease: String,
    pub treatment: Treatment,
}

/// Để chọn nhóm thuốc: Kho đang có nhóm nào, lần phun trước ở đồi này dùng nhóm nào.
/// Không có tên thuốc, số lượng.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MedicineHints {
    /// Mỗi loại thuốc còn trong Kho một dòng, một loại có thể có nhiều nhóm
    pub in_stock: Vec<Vec<String>>,
    pub last_groups: Vec<String>,
}

pub struct GuessRow {
    pub diagnosis_id: Uuid,
    pub disease: String,
    pub check_text: String,
}

/// Một bệnh AI nghi ngờ, kèm cách kiểm tra lại ngoài vườn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Guess {
    pub disease: String,
    pub check: String,
}

/// Ảnh đã rõ bệnh của vườn, gửi kèm để AI so.
pub struct Sample {
    pub disease: String,
    pub photo: Vec<u8>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PestSummary {
    /// Đã khai báo khóa Gemini
    pub is_enabled: bool,
    /// Ảnh vừa có AI đoán vừa rõ bệnh thật
    pub checked_count: i64,
    /// Trong đó, bệnh AI nêu đầu tiên là đúng
    pub right_count: i64,
    pub waiting_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct DiseaseInput {
    /// `null` là đã xem mà vẫn chưa rõ
    pub disease: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub id: Uuid,
    /// Để giao việc đúng đồi
    pub hill_id: Option<Uuid>,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub note: String,
    /// JPEG dạng base64, đủ nhỏ để gửi kèm danh sách
    pub thumbnail: String,
    pub created_by_name: String,
    pub created_at: DateTime<Utc>,
    pub is_asked: bool,
    /// AI nghi ngờ, giống nhất đứng đầu
    pub guesses: Vec<Guess>,
    pub sample_count: i32,
    /// Bệnh thật, trống là chưa biết
    pub disease: String,
    pub is_unsure: bool,
    /// AI đoán đúng hay sai, trống khi chưa có AI đoán hoặc chưa rõ bệnh thật
    pub is_right: Option<bool>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<DateTime<Utc>>,
    /// Trống là chưa ghi kết quả xử lý
    pub treatment: Option<Treatment>,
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
    pub disease: String,
    pub created_at: DateTime<Utc>,
}
