use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::farm::farm_logs::model::FarmLogKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum DayStatus {
    Full,
    Half,
    Off,
}

/// Một nhân sự và số ngày công trong tháng đang xem.
#[derive(Debug)]
pub struct StaffRow {
    pub id: Uuid,
    pub name: String,
    pub position: String,
    pub is_active: bool,
    pub worked_days: Decimal,
    pub off_days: i64,
    /// Tháng này đã trả lương nên khóa chấm công
    pub is_locked: bool,
}

pub struct DayRow {
    pub staff_id: Uuid,
    pub work_date: NaiveDate,
    pub status: DayStatus,
}

#[derive(Debug, Serialize)]
pub struct StaffDay {
    pub date: NaiveDate,
    pub status: DayStatus,
    pub works: Vec<DayWork>,
}

/// Trong ngày ở lô nào, làm gì.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayWork {
    pub id: Uuid,
    #[serde(skip_serializing)]
    pub staff_id: Uuid,
    #[serde(skip_serializing)]
    pub work_date: NaiveDate,
    pub plot_name: Option<String>,
    /// Trống là tất cả các đồi đang canh tác
    pub hill_name: Option<String>,
    pub kind: FarmLogKind,
    pub note: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkInput {
    pub date: NaiveDate,
    /// `null` là tất cả các đồi. Phải gửi rõ, thiếu thì báo lỗi
    #[serde(deserialize_with = "Option::deserialize")]
    pub plot_id: Option<Uuid>,
    pub kind: FarmLogKind,
    #[serde(default)]
    pub note: String,
}

/// Nhân sự đang ở một lô hôm nay, cho màn hình Đồi canh tác.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffToday {
    pub id: Uuid,
    pub name: String,
    /// Trống là tất cả các đồi đang canh tác
    pub plot_id: Option<Uuid>,
    pub kind: FarmLogKind,
    pub note: String,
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
pub struct StaffMonth {
    pub id: Uuid,
    pub name: String,
    pub position: String,
    pub is_active: bool,
    /// Nửa ngày tính 0,5
    pub worked_days: Decimal,
    pub off_days: i64,
    pub is_locked: bool,
    pub days: Vec<StaffDay>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaffInput {
    pub name: String,
    pub position: String,
    /// Người nghỉ hẳn thì tắt, không xóa để giữ sổ lương
    pub is_active: bool,
}

/// `status` trống là bỏ chấm ngày đó.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DayInput {
    pub date: NaiveDate,
    pub status: Option<DayStatus>,
}
