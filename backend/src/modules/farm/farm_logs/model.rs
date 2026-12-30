use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::warehouse::stock::model::{Supply, SupplyUse};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum FarmLogKind {
    Fertilizing,
    Spraying,
    Watering,
    Pruning,
    Mowing,
    FlowerTreatment,
    Other,
}

impl FarmLogKind {
    /// Việc có dùng thuốc nên cần theo dõi ngày cách ly.
    pub fn has_quarantine(self) -> bool {
        matches!(self, Self::Spraying | Self::FlowerTreatment)
    }

    /// Việc thường dùng phân, thuốc nên phải hỏi lượng đã dùng.
    pub fn needs_supplies(self) -> bool {
        self == Self::Fertilizing || self.has_quarantine()
    }
}

/// Bộ lọc danh sách, để trống là lấy hết.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLogFilter {
    pub plot_id: Option<Uuid>,
}

pub struct FarmLogRow {
    pub id: Uuid,
    pub kind: FarmLogKind,
    pub plot_name: Option<String>,
    /// Trống là tất cả các đồi đang canh tác
    pub hill_name: Option<String>,
    pub done_on: NaiveDate,
    pub quarantine_until: Option<NaiveDate>,
    pub is_quarantined: bool,
    pub note: String,
    pub workers: Vec<String>,
    pub created_by_name: String,
    pub is_cancelled: bool,
}

pub struct UsedSupplyRow {
    pub farm_log_id: Uuid,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub moa_groups: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsedSupply {
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    /// Nhóm IRAC, FRAC của thuốc, đang ghi ở Kho
    pub moa_groups: Vec<String>,
}

/// Lần dùng thuốc gần nhất ở một đồi, để nhắc khi sắp dùng lại đúng nhóm đó.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastSpray {
    pub plot_id: Uuid,
    pub done_on: NaiveDate,
    pub moa_groups: Vec<String>,
}

/// Một dòng nhật ký. Không có tiền.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLog {
    pub id: Uuid,
    pub kind: FarmLogKind,
    pub plot_name: Option<String>,
    /// Trống là tất cả các đồi đang canh tác
    pub hill_name: Option<String>,
    pub done_on: NaiveDate,
    /// Ngày hết cách ly: ngày phun cộng số ngày cách ly
    pub quarantine_until: Option<NaiveDate>,
    /// Hôm nay chưa tới ngày hết cách ly
    pub is_quarantined: bool,
    pub note: String,
    pub supplies: Vec<UsedSupply>,
    /// Tên thợ, chỉ có khi nhật ký tự ghi từ việc khoán
    pub workers: Vec<String>,
    pub created_by_name: String,
    pub is_cancelled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub name: String,
    pub hill_name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLogOptions {
    pub plots: Vec<PlotOption>,
    pub supplies: Vec<Supply>,
    pub last_sprays: Vec<LastSpray>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLogInput {
    pub request_id: Uuid,
    pub kind: FarmLogKind,
    pub plot_id: Uuid,
    pub done_on: NaiveDate,
    pub quarantine_days: Option<i32>,
    #[serde(default)]
    pub note: String,
    pub supplies: Vec<SupplyUse>,
}

/// Vật tư đã dùng cho một việc khoán, người bấm Xong việc nhập.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuppliesUsed {
    /// Danh sách trống là không dùng gì trong kho
    pub supplies: Vec<SupplyUse>,
    pub quarantine_days: Option<i32>,
}

/// Một việc khoán vừa xong, để ghi thành một dòng nhật ký.
pub struct FinishedWork {
    pub kind: FarmLogKind,
    /// Trống là tất cả các đồi đang canh tác
    pub plot_id: Option<Uuid>,
    pub done_on: NaiveDate,
    pub task_name: String,
    pub used: SuppliesUsed,
}

/// Phần đã lưu, để đối chiếu khi máy người dùng gửi lại.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedLog {
    pub kind: FarmLogKind,
    /// Trống là tất cả các đồi đang canh tác
    pub plot_id: Option<Uuid>,
    pub done_on: NaiveDate,
    pub quarantine_days: Option<i32>,
    pub note: String,
}

/// Lần gần nhất của một loại việc, tính cả vườn.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentWork {
    pub kind: FarmLogKind,
    /// Trống là tất cả các đồi
    pub hill_name: Option<String>,
    pub done_on: NaiveDate,
    /// Số lần trong 30 ngày, tính cả hôm nay
    pub count_30_days: i64,
}

/// Một dòng trong dòng thời gian. Không có tiền.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineWork {
    pub id: Uuid,
    pub kind: FarmLogKind,
    /// Trống là tất cả các đồi
    pub hill_name: Option<String>,
    pub done_on: NaiveDate,
    pub note: String,
}

/// Đồi đang cách ly thuốc, ngày hết cách ly.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quarantine {
    pub hill_name: String,
    pub until: NaiveDate,
}

/// Một dòng nhật ký để Hỏi AI đọc. Không có ghi chú, tên người, tiền, tên thuốc.
pub struct JournalWork {
    pub done_on: NaiveDate,
    pub kind: FarmLogKind,
    /// Trống là tất cả các đồi
    pub hill_name: Option<String>,
    /// Tên phân đã bón
    pub fertilizers: Vec<String>,
    /// Có dùng thuốc, kể cả thuốc chưa rõ nhóm
    pub has_medicine: bool,
    pub moa_groups: Vec<String>,
    pub pests: Vec<String>,
}

/// Lần cuối của một loại việc ở một đồi, tìm trong cả nhật ký.
pub struct LastDone {
    pub hill_name: String,
    pub kind: FarmLogKind,
    pub done_on: NaiveDate,
}
