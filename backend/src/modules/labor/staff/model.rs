use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
