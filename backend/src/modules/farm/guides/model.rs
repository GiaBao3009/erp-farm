use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::farm::{farm_logs::model::FarmLogKind, plots::model::TreeAge};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum TreeGroup {
    Young,
    Fruiting,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub id: Uuid,
    pub name: String,
    pub tree_group: TreeGroup,
}

/// Một việc nên làm trong giai đoạn, dùng chung cho mọi đồi ở giai đoạn đó.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: Uuid,
    pub stage_id: Uuid,
    pub name: String,
    pub kind: FarmLogKind,
    pub note: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillStage {
    pub hill_id: Uuid,
    pub hill_name: String,
    /// Trống là chưa chọn giai đoạn
    pub stage_id: Option<Uuid>,
    pub started_on: Option<NaiveDate>,
    /// `true`: app tự chọn giai đoạn theo tháng trồng. `false`: người dùng chọn
    pub is_by_age: bool,
    /// Trống khi chưa đủ tháng và năm trồng
    pub age: Option<TreeAge>,
}

/// Một việc nên làm ở một đồi đã làm tới đâu trong giai đoạn này.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub hill_id: Uuid,
    pub task_id: Uuid,
    /// Số lần có trong Nhật ký, tính từ ngày đồi vào giai đoạn
    pub done_count: i64,
    pub last_done_on: Option<NaiveDate>,
    /// Đã giao cho thợ, chưa xong
    pub is_assigned: bool,
}

#[derive(Debug, Serialize)]
pub struct Guide {
    pub stages: Vec<Stage>,
    pub tasks: Vec<Task>,
    /// Chỉ các đồi đang canh tác
    pub hills: Vec<HillStage>,
    pub progress: Vec<Progress>,
}

/// Việc chưa làm đầu tiên của mỗi đồi, hiện ở Tổng quan.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub hill_id: Uuid,
    pub hill_name: String,
    pub stage_name: String,
    pub task_name: String,
    pub kind: FarmLogKind,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HillStageInput {
    pub stage_id: Uuid,
    pub started_on: NaiveDate,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub stage_id: Uuid,
    pub name: String,
    pub kind: FarmLogKind,
    #[serde(default)]
    pub note: String,
}
