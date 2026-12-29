use serde::{Deserialize, Serialize};

/// Loại việc AI làm. Mỗi loại chọn được một model riêng.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum AiTask {
    /// Nghe nói hoặc đọc chữ, soạn việc và sự cố
    Voice,
    /// Đọc hóa đơn
    Bill,
    /// Đọc nhãn thuốc
    Label,
    /// Hỏi AI trong Cẩm nang
    Advice,
    /// Đoán bệnh trên ảnh cây
    Pest,
}

pub const AI_TASKS: &[AiTask] = &[
    AiTask::Voice,
    AiTask::Bill,
    AiTask::Label,
    AiTask::Advice,
    AiTask::Pest,
];

#[derive(Debug, Serialize)]
pub struct AiModel {
    pub task: AiTask,
    pub model: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    /// Đã khai báo khóa Gemini trong `.env`
    pub is_enabled: bool,
    pub models: Vec<AiModel>,
    /// Các model khóa này gọi được. Trống khi chưa có khóa hoặc không hỏi được Google
    pub available: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AiModelInput {
    pub model: String,
}
