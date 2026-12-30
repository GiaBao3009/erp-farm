use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::farm::farm_logs::model::FarmLogKind;

#[derive(Debug, Deserialize)]
pub struct QuestionInput {
    pub question: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdviceOptions {
    /// Máy chủ đã có khóa Gemini
    pub is_enabled: bool,
    /// Gợi ý tự soạn của tuần này. Trống là chưa có
    pub weekly: Option<Advice>,
}

/// Câu trả lời đã qua kiểm tra. Bản tự gợi ý mỗi tuần lưu nguyên dạng này.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub question: String,
    /// Một câu chung cho cả vườn. Có thể trống
    pub intro: String,
    pub asked_on: NaiveDate,
    /// Ngày của dòng nhật ký mới nhất đã gửi AI. Trống là chưa có ghi chép
    pub log_until: Option<NaiveDate>,
    /// Người hỏi không được xem Nhật ký thì không gửi nhật ký cho AI
    #[serde(default)]
    pub is_log_hidden: bool,
    /// Ngày cuối của dự báo đã gửi AI. Trống là không có dự báo
    pub forecast_until: Option<NaiveDate>,
    pub hills: Vec<HillAdvice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdviceState {
    /// Có việc nên làm, giao được
    Todo,
    /// Việc này đã giao, chưa xong
    Assigned,
    /// Không cần làm gì
    Nothing,
    /// Hỏi chuyện đã làm: `why` là câu trả lời, không có việc để giao
    Answered,
    /// Đồi chưa chọn giai đoạn
    NoStage,
    /// AI không trả lời cho đồi này, hoặc nêu tên thuốc, liều lượng nên app bỏ
    Unusable,
}

/// Do máy chủ quyết định, không lấy theo lời AI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdviceSource {
    /// Trùng với một việc có thật trong giai đoạn của đồi
    Guide,
    /// AI tự nghĩ, chưa kiểm chứng
    Ai,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HillAdvice {
    pub hill_id: Uuid,
    pub hill_name: String,
    pub stage_name: Option<String>,
    /// Để điền sẵn phiếu giao việc
    pub plot_id: Option<Uuid>,
    pub state: AdviceState,
    pub task_name: String,
    pub task_kind: Option<FarmLogKind>,
    pub why: String,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub source: Option<AdviceSource>,
}

/// Việc đã giao chưa xong. Không có tên người và tiền.
pub struct OpenWork {
    pub task_name: String,
    /// Trống là tất cả các đồi
    pub hill_name: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}
