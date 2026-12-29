use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    modules::{
        farm::farm_logs::model::{FarmLogKind, LastSpray, SuppliesUsed},
        labor::salaries::model::SalaryWages,
        warehouse::stock::model::{Supply, SupplyUse},
    },
    shared::{money_source::PaidFrom, photo::PhotoInput},
};

/// Cách tính tiền khoán.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum PricingMethod {
    /// Trọn gói: nhập thẳng thành tiền
    LumpSum,
    /// Theo số lượng: khối lượng x đơn giá
    Quantity,
    /// Theo diện tích: số ha x đơn giá
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum WorkOrderStatus {
    /// Chưa xong
    InProgress,
    /// Đã xong, chưa thanh toán
    Done,
    /// Đã thanh toán, khóa
    Paid,
}

/// Việc khoán của một thợ. Có tiền, không trả thẳng ra API của tổ trưởng.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkOrder {
    pub id: Uuid,
    pub worker_id: Uuid,
    pub worker_name: String,
    pub task_name: String,
    pub task_kind: FarmLogKind,
    /// Trống là tất cả các đồi đang canh tác
    pub plot_id: Option<Uuid>,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    /// Trống là giám đốc chưa điền tiền
    pub pricing_method: Option<PricingMethod>,
    pub quantity: Option<Decimal>,
    pub unit: Option<String>,
    pub unit_price: Option<Decimal>,
    pub amount: Option<Decimal>,
    pub status: WorkOrderStatus,
    pub done_at: Option<DateTime<Utc>>,
    pub paid_at: Option<DateTime<Utc>>,
    pub note: String,
    /// Qua ngày kết thúc mà chưa xong, hoặc xong sau ngày kết thúc
    pub is_late: bool,
    pub deduction: Decimal,
    pub deduction_reason: String,
    /// Thực trả = thành tiền - số trừ
    pub paid_amount: Option<Decimal>,
    /// Cộng các lần đã trả, kể cả ứng trước
    pub paid_so_far: Decimal,
    /// Còn phải trả = thực trả - các lần đã trả
    pub left_amount: Option<Decimal>,
}

/// Một lần trả cho thợ.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: Uuid,
    pub work_order_id: Uuid,
    pub paid_on: NaiveDate,
    pub amount: Decimal,
    pub note: String,
    pub paid_from: PaidFrom,
    pub payer: String,
}

/// Trả một phần hoặc ứng trước.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub request_id: Uuid,
    pub paid_on: NaiveDate,
    pub amount: Decimal,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkOrderDetail {
    #[serde(flatten)]
    pub order: WorkOrder,
    /// Tên những người khác cùng việc, cùng lô, cùng ngày mà chưa có tiền
    pub same_unpriced_workers: Vec<String>,
    pub payments: Vec<Payment>,
}

/// Phần việc của một thợ, không có tiền.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub task_name: String,
    pub task_kind: FarmLogKind,
    /// `null` là tất cả các đồi. Phải gửi rõ, thiếu thì báo lỗi
    #[serde(deserialize_with = "Option::deserialize")]
    pub plot_id: Option<Uuid>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    #[serde(default)]
    pub note: String,
    /// Vật tư dự kiến cho cả việc. Không gửi thì giữ như cũ
    pub supplies: Option<Vec<SupplyUse>>,
    #[serde(default)]
    pub photo: PhotoChange,
}

/// Đổi ảnh kèm theo việc.
#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhotoChange {
    #[default]
    Keep,
    Remove,
    Replace(PhotoInput),
}

/// Một vật tư dự kiến dùng cho một việc.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedSupply {
    #[serde(skip_serializing)]
    pub work_order_id: Uuid,
    pub supply_id: Uuid,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub moa_groups: Vec<String>,
    pub photo_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PricingInput {
    pub pricing_method: PricingMethod,
    /// Chỉ dùng khi khoán theo số lượng, diện tích
    pub quantity: Option<Decimal>,
    pub unit: Option<String>,
    pub unit_price: Option<Decimal>,
    /// Chỉ dùng khi khoán trọn gói. Cách khác thì BE tự tính
    pub amount: Option<Decimal>,
    /// Ghi cùng số tiền này cho từng người trong `same_unpriced_workers`
    #[serde(default)]
    pub apply_to_same: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusInput {
    pub status: WorkOrderStatus,
    /// Số tiền trừ, chỉ dùng khi thanh toán. Trống là không trừ
    pub deduction: Option<Decimal>,
    #[serde(default)]
    pub deduction_reason: String,
    /// Lần trả cuối lấy tiền từ đâu, chỉ dùng khi thanh toán
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
    /// Phân thuốc đã dùng, chỉ khi báo xong và `FinishQuestion` có hỏi
    pub supplies_used: Option<SuppliesUsed>,
}

/// Trước khi báo xong: có phải nhập phân thuốc đã dùng không. Không có tiền.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishQuestion {
    pub kind: FarmLogKind,
    /// Vật tư để chọn. Trống là không phải hỏi, báo xong được luôn
    pub supplies: Option<Vec<Supply>>,
    /// Lượng dự kiến lúc giao việc, để điền sẵn
    pub planned: Vec<PlannedSupply>,
    /// Lần dùng thuốc trước ở đồi này. Việc cho tất cả các đồi thì mỗi đồi một dòng
    pub last_sprays: Vec<LastSpray>,
}

/// Một người trong nhóm làm chung một việc.
pub struct GroupMember {
    pub id: Uuid,
    pub status: WorkOrderStatus,
    /// Ngày xong theo giờ Việt Nam
    pub done_on: Option<NaiveDate>,
    /// Dòng nhật ký đã ghi và chưa hủy
    pub farm_log_id: Option<Uuid>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Deduction {
    pub amount: Decimal,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct WorkOrderFilter {
    pub status: Option<WorkOrderStatus>,
    /// Chỉ lấy việc chưa điền tiền
    #[serde(default)]
    pub unpriced: bool,
    /// Chỉ lấy việc đã điền tiền
    #[serde(default)]
    pub priced: bool,
}

/// Tiền khoán của một việc chưa xong hoặc xong hôm nay. Trống là chưa có giá.
#[derive(Debug, Serialize)]
pub struct OpenAmount {
    pub id: Uuid,
    pub amount: Option<Decimal>,
}

/// Các con số của việc khoán ở đầu thẻ Tiền công.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobWages {
    /// Việc đã xong, đã có giá, chưa trả hết
    pub due_amount: Decimal,
    pub due_count: i64,
    pub late_count: i64,
    pub unpriced_count: i64,
    /// Đang làm hoặc chưa vào làm, đã có giá
    pub doing_count: i64,
}

/// Đầu thẻ Tiền công. Lương trống khi người xem không có quyền Lương, tổng cũng không gồm lương.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wages {
    pub due_total: Decimal,
    pub jobs: JobWages,
    pub salary_due_amount: Option<Decimal>,
    pub salaries: Option<SalaryWages>,
    /// Đã trả trong tháng này
    pub paid_this_month: Decimal,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Pricing {
    pub method: PricingMethod,
    pub quantity: Option<Decimal>,
    pub unit: Option<String>,
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
}

/// Tiền công đã trả trong một khoảng ngày.
#[derive(Debug, Serialize)]
pub struct PaidTotal {
    pub amount: Decimal,
    pub count: i64,
}

/// Một thợ trong báo cáo nhân công theo tháng.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerReport {
    pub worker_id: Uuid,
    pub worker_name: String,
    /// Số việc làm xong trong tháng, tiền khoán của những việc đó
    pub done_count: i64,
    pub done_amount: Decimal,
    /// Thực trả trong tháng, kể cả trả cho việc của tháng trước
    pub paid_amount: Decimal,
    /// Cộng dồn tới hết tháng: việc đã xong mà chưa trả đủ
    pub unpaid_amount: Decimal,
    /// Cộng dồn tới hết tháng: đã ứng cho việc chưa xong
    pub advance_amount: Decimal,
    /// Việc đã xong, chưa trả mà chưa ghi tiền khoán, nên số còn nợ đang thiếu
    pub unpriced_count: i64,
    /// Còn việc đã xong mà chưa trả, kể cả việc chưa ghi tiền
    pub is_unpaid: bool,
}

/// Báo cáo nhân công: tổng của cả vườn và từng thợ.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaborReport {
    pub done_count: i64,
    pub done_amount: Decimal,
    pub paid_amount: Decimal,
    pub unpaid_amount: Decimal,
    pub advance_amount: Decimal,
    pub unpriced_count: i64,
    pub workers: Vec<WorkerReport>,
}
