use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::labor::{attendance::model::DayItem, staff::model::StaffToday};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hill {
    pub id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plot {
    pub id: Uuid,
    pub hill_id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
    pub tree_count: Option<i32>,
    pub planting_year: Option<i32>,
    pub is_active: bool,
}

/// Hy bỏ phần lô trên màn hình 28/12/2026: mỗi đồi có đúng một lô, chỉ để việc, nhật ký, kho gắn vào.
#[derive(Debug, Serialize)]
pub struct HillWithPlots {
    #[serde(flatten)]
    pub hill: Hill,
    pub plots: Vec<Plot>,
}

/// Hôm nay ai đang làm gì, FE xếp vào từng đồi theo `plotId`.
#[derive(Debug, Serialize)]
pub struct PlotsToday {
    /// Thợ khoán
    pub workers: Vec<DayItem>,
    /// Quản lý vườn, kỹ thuật
    pub staff: Vec<StaffToday>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HillInput {
    pub name: String,
    pub area_ha: Option<Decimal>,
    pub tree_count: Option<i32>,
    pub planting_year: Option<i32>,
    /// `false`: chưa canh tác, không chọn được khi giao việc
    pub is_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum TreeChangeKind {
    /// Cây chết: bớt cây đang sống
    Dead,
    /// Trồng dặm: thêm cây đang sống
    Replanted,
}

/// Một dòng trong sổ cây.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeChange {
    pub id: Uuid,
    pub plot_id: Uuid,
    pub kind: TreeChangeKind,
    pub quantity: i32,
    pub changed_on: NaiveDate,
    pub note: String,
    pub created_by_name: String,
}

/// Sổ cây của một đồi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeBook {
    pub hill_name: String,
    /// Số cây đang sống. Trống là chưa ghi số cây của đồi
    pub tree_count: Option<i32>,
    pub dead_total: i64,
    pub replanted_total: i64,
    /// Mới nhất đứng trước
    pub changes: Vec<TreeChange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeChangeInput {
    pub request_id: Uuid,
    pub plot_id: Uuid,
    pub kind: TreeChangeKind,
    pub quantity: i32,
    pub changed_on: NaiveDate,
    #[serde(default)]
    pub note: String,
}
