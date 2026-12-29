use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::{
    farm::farm_logs::model::{FarmLogKind, LastSpray, SuppliesUsed},
    labor::work_orders::model::{PlannedSupply, TaskInput, WorkOrderStatus},
    warehouse::stock::model::Supply,
};

/// Thợ thuê, không đăng nhập.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Worker {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

/// Việc của một người, không có tiền vì tổ trưởng xem được.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assignment {
    pub id: Uuid,
    pub worker_name: String,
    pub task_name: String,
    pub task_kind: FarmLogKind,
    /// Trống là tất cả các đồi đang canh tác
    pub plot_id: Option<Uuid>,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub status: WorkOrderStatus,
    pub is_late: bool,
    /// Ngày bấm Vào làm lần đầu. Trống là chưa vào làm
    pub started_on: Option<NaiveDate>,
    pub note: String,
    pub photo_id: Option<Uuid>,
}

/// Một người làm chung việc.
#[derive(Debug, Serialize)]
pub struct Coworker {
    pub id: Uuid,
    pub name: String,
}

/// Việc của một người kèm vật tư dự kiến, cho form sửa và nút Giao lại.
#[derive(Debug, Serialize)]
pub struct AssignmentDetail {
    #[serde(flatten)]
    pub assignment: Assignment,
    pub supplies: Vec<PlannedSupply>,
    /// Những người làm chung việc này, kể cả người này
    pub coworkers: Vec<Coworker>,
}

/// Một dòng trong danh sách của ngày.
#[derive(Debug, Serialize)]
pub struct DayItem {
    #[serde(flatten)]
    pub assignment: Assignment,
    pub entries: Vec<Attendance>,
    /// Vật tư dự kiến cho cả việc
    pub supplies: Vec<PlannedSupply>,
}

/// Một lần vào làm rồi về. `check_out_at` trống là chưa về.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attendance {
    pub id: Uuid,
    pub work_order_id: Uuid,
    pub work_date: NaiveDate,
    pub check_in_at: DateTime<Utc>,
    pub check_out_at: Option<DateTime<Utc>>,
    /// Giờ do người nhập tay, không phải giờ lúc bấm
    pub is_time_edited: bool,
    #[serde(skip_serializing)]
    pub created_by: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhotoQuery {
    /// Ảnh nhỏ cho danh sách
    #[serde(default)]
    pub is_small: bool,
}

#[derive(Deserialize)]
pub struct DayQuery {
    /// Trống là mọi việc chưa xong và việc xong hôm nay
    pub date: Option<NaiveDate>,
}

/// Dữ liệu cho form thêm người.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceOptions {
    pub workers: Vec<WorkerOption>,
    pub plots: Vec<PlotOption>,
    /// Các việc ghi gần đây
    pub tasks: Vec<RecentTask>,
    /// Vật tư để chọn. Không có tiền
    pub supplies: Vec<Supply>,
    pub last_sprays: Vec<LastSpray>,
}

#[derive(Debug, Serialize)]
pub struct RecentTask {
    pub name: String,
    pub kind: FarmLogKind,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerOption {
    pub id: Uuid,
    pub name: String,
    /// Việc đang làm dở, để khỏi ghi trùng
    pub current_task: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub name: String,
    pub hill_id: Uuid,
    pub hill_name: String,
    pub is_active: bool,
}

/// Thêm nhiều người cùng một việc. Mỗi người thành một việc khoán riêng.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInput {
    pub workers: Vec<NewWorker>,
    #[serde(flatten)]
    pub task: TaskInput,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewWorker {
    pub request_id: Uuid,
    /// Thợ đã có trong danh sách. Trống thì dùng `worker_name`
    pub worker_id: Option<Uuid>,
    /// Thợ mới: chưa có tên này thì tạo luôn
    pub worker_name: Option<String>,
    /// Tiền khoán trọn gói của riêng người này. Trống là điền sau ở Tiền khoán
    pub amount: Option<Decimal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoneInput {
    pub is_done: bool,
    /// Phân thuốc đã dùng, chỉ khi `FinishQuestion` có hỏi
    pub supplies_used: Option<SuppliesUsed>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckInInput {
    pub id: Uuid,
    pub work_order_id: Uuid,
    pub check_in_at: DateTime<Utc>,
    /// Chỉ dùng khi ghi bù
    pub check_out_at: Option<DateTime<Utc>>,
    /// Ghi bù: giờ do người nhập tay
    #[serde(default)]
    pub is_manual: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckOutInput {
    pub ids: Vec<Uuid>,
    pub check_out_at: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeInput {
    pub check_in_at: DateTime<Utc>,
    pub check_out_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerInput {
    pub name: String,
    pub is_active: bool,
}
