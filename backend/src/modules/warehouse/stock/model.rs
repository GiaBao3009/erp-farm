use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{modules::capital::payables::model::CreditInput, shared::money_source::PaidFrom};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum SupplyCategory {
    Fertilizer,
    Pesticide,
    Tool,
    #[default]
    Other,
}

impl SupplyCategory {
    /// Tên trên file Excel, trùng với chữ trên màn hình.
    pub fn label(self) -> &'static str {
        match self {
            Self::Fertilizer => "Phân bón",
            Self::Pesticide => "Thuốc",
            Self::Tool => "Nông cụ, máy",
            Self::Other => "Khác",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum MovementKind {
    Receipt,
    Issue,
    /// Dòng đảo của một phiếu bị hủy, không hiện trên sổ kho
    Reversal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Supply {
    pub id: Uuid,
    pub name: String,
    pub category: SupplyCategory,
    pub unit: String,
    pub min_quantity: Option<Decimal>,
    /// Số ngày cách ly ghi trên nhãn, chỉ có ở thuốc
    pub quarantine_days: Option<i32>,
    pub is_active: bool,
    pub quantity: Decimal,
    /// Hoạt chất ghi trên nhãn, chỉ có ở thuốc
    pub active_ingredients: String,
    /// Trị gì, các mã trong `PESTS`
    pub pests: Vec<String>,
    /// Nhóm cơ chế tác động: `IRAC 4A`, `FRAC 3`
    pub moa_groups: Vec<String>,
    /// Lần đổi ảnh gần nhất. Trống là chưa có ảnh
    pub photo_at: Option<DateTime<Utc>>,
}

/// Các mã trị sâu bệnh, trùng với ràng buộc của bảng.
pub const PESTS: &[&str] = &[
    "caterpillar",
    "planthopper",
    "mite",
    "fungus",
    "thrips",
    "aphid",
    "other",
];

/// Một hoạt chất và nhóm của nó, để app tự gợi ý nhóm.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoaIngredient {
    pub name: String,
    pub moa_group: String,
}

/// Tiền hàng còn lại của một vật tư, tính theo nhập trước xuất trước.
pub struct SupplyValue {
    pub supply_id: Uuid,
    pub value: Option<Decimal>,
    pub has_unpriced: bool,
}

/// Một vật tư và số còn trong kho.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyStock {
    #[serde(flatten)]
    pub supply: Supply,
    pub is_low: bool,
    /// `None` khi chưa ghi giá hoặc người xem không có quyền xem tiền
    pub value: Option<Decimal>,
    /// Có phần hàng còn lại chưa ghi giá, không nằm trong `value`
    pub has_unpriced: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockValue {
    pub total: Decimal,
    /// Số vật tư có phần hàng chưa ghi giá, phần đó không nằm trong `total`
    pub unpriced_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockOverview {
    pub receipts_today: i64,
    pub issues_today: i64,
    /// `None` khi người xem không có quyền xem tiền
    pub value: Option<StockValue>,
    pub supplies: Vec<SupplyStock>,
}

pub struct DayCounts {
    pub receipts: i64,
    pub issues: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub name: String,
    pub hill_name: String,
}

/// Một dòng trên sổ kho.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Movement {
    pub id: Uuid,
    pub kind: MovementKind,
    pub supply_name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub unit_price: Option<Decimal>,
    pub moved_on: NaiveDate,
    pub plot_name: Option<String>,
    pub hill_name: Option<String>,
    pub note: String,
    pub created_by_name: String,
    pub is_reversed: bool,
    /// Do nhật ký canh tác tự tạo, chỉ hủy được ở nhật ký
    pub is_from_farm_log: bool,
}

/// Một vật tư đã dùng cho một dòng nhật ký canh tác.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyUse {
    pub supply_id: Uuid,
    pub quantity: Decimal,
}

/// Dữ liệu để ghi một dòng vào `stock_movements`.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovementRecord {
    pub supply_id: Uuid,
    pub kind: MovementKind,
    pub quantity: Decimal,
    pub unit_price: Option<Decimal>,
    pub moved_on: NaiveDate,
    pub plot_id: Option<Uuid>,
    pub note: String,
    /// Chỉ có nghĩa ở phiếu nhập
    pub paid_from: PaidFrom,
    pub payer: String,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyInput {
    pub name: String,
    pub category: SupplyCategory,
    pub unit: String,
    pub min_quantity: Option<Decimal>,
    /// Số ngày cách ly ghi trên nhãn, chỉ có ở thuốc
    pub quarantine_days: Option<i32>,
    pub is_active: bool,
    #[serde(default)]
    pub active_ingredients: String,
    #[serde(default)]
    pub pests: Vec<String>,
    #[serde(default)]
    pub moa_groups: Vec<String>,
    /// JPEG dạng base64. Không gửi thì giữ ảnh cũ, chuỗi trống thì bỏ ảnh
    pub photo: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptInput {
    pub request_id: Uuid,
    pub supply_id: Uuid,
    pub quantity: Decimal,
    pub unit_price: Option<Decimal>,
    pub moved_on: NaiveDate,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub paid_from: PaidFrom,
    /// Người trả hộ, khi `paid_from` là `member`
    #[serde(default)]
    pub payer: String,
    /// Bắt buộc khi mua chịu
    pub credit: Option<CreditInput>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueInput {
    pub request_id: Uuid,
    pub supply_id: Uuid,
    pub quantity: Decimal,
    pub plot_id: Option<Uuid>,
    pub moved_on: NaiveDate,
    #[serde(default)]
    pub note: String,
}

/// Tiền vật tư mua về kho trong một khoảng ngày.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoughtTotal {
    pub amount: Decimal,
    pub count: i64,
    /// Phiếu nhập chưa ghi giá, nên số tiền đang thiếu
    pub unpriced_count: i64,
}

/// Một vật tư mua về trong kỳ.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoughtSupply {
    pub supply_id: Uuid,
    pub name: String,
    pub category: SupplyCategory,
    pub unit: String,
    pub quantity: Decimal,
    pub amount: Decimal,
    pub unpriced_count: i64,
}

/// Một vật tư đã dùng cho một đồi trong kỳ.
pub struct UsedRow {
    pub hill_name: Option<String>,
    pub supply_id: Uuid,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub amount: Decimal,
    pub has_unpriced: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsedSupply {
    pub supply_id: Uuid,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
    pub amount: Decimal,
    /// Có phần hàng lấy từ phiếu nhập chưa ghi giá, nên số tiền đang thiếu
    pub has_unpriced: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillUse {
    /// Trống là dùng chung, không ghi cho đồi nào
    pub hill_name: Option<String>,
    pub amount: Decimal,
    pub supplies: Vec<UsedSupply>,
}

/// Báo cáo vật tư: mua gì, mỗi đồi dùng bao nhiêu.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyReport {
    pub bought_amount: Decimal,
    pub used_amount: Decimal,
    pub bought: Vec<BoughtSupply>,
    pub hills: Vec<HillUse>,
}
