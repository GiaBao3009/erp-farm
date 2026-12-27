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
}

/// Bộ lọc danh sách, để trống là lấy hết.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLogFilter {
    pub plot_id: Option<Uuid>,
}

pub struct FarmLogRow {
    pub id: Uuid,
    pub kind: FarmLogKind,
    pub plot_name: String,
    pub hill_name: String,
    pub done_on: NaiveDate,
    pub quarantine_until: Option<NaiveDate>,
    pub is_quarantined: bool,
    pub note: String,
    pub created_by_name: String,
    pub is_cancelled: bool,
}

pub struct UsedSupplyRow {
    pub farm_log_id: Uuid,
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsedSupply {
    pub name: String,
    pub unit: String,
    pub quantity: Decimal,
}

/// Một dòng nhật ký. Không có tiền.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmLog {
    pub id: Uuid,
    pub kind: FarmLogKind,
    pub plot_name: String,
    pub hill_name: String,
    pub done_on: NaiveDate,
    /// Ngày hết cách ly: ngày phun cộng số ngày cách ly
    pub quarantine_until: Option<NaiveDate>,
    /// Hôm nay chưa tới ngày hết cách ly
    pub is_quarantined: bool,
    pub note: String,
    pub supplies: Vec<UsedSupply>,
    pub created_by_name: String,
    pub is_cancelled: bool,
}

/// Lô đang trong thời gian cách ly thuốc.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quarantine {
    pub plot_id: Uuid,
    pub plot_name: String,
    pub hill_name: String,
    pub until: NaiveDate,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotOption {
    pub id: Uuid,
    pub name: String,
    pub hill_name: String,
}

#[derive(Debug, Serialize)]
pub struct FarmLogOptions {
    pub plots: Vec<PlotOption>,
    pub supplies: Vec<Supply>,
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

/// Phần đã lưu, để đối chiếu khi máy người dùng gửi lại.
#[derive(Debug, PartialEq, Eq)]
pub struct SavedLog {
    pub kind: FarmLogKind,
    pub plot_id: Uuid,
    pub done_on: NaiveDate,
    pub quarantine_days: Option<i32>,
    pub note: String,
}
