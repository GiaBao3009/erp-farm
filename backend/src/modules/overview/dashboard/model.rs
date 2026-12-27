use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use crate::modules::{
    farm::farm_logs::model::{FarmLog, Quarantine},
    labor::attendance::model::DayItem,
    warehouse::stock::model::Supply,
};

/// Số liệu màn hình Tổng quan. Phần người dùng không được xem thì trống.
#[derive(Debug, Serialize)]
pub struct Dashboard {
    /// Hôm nay theo giờ Việt Nam
    pub date: NaiveDate,
    pub hills: Vec<HillSummary>,
    /// Cần quyền xem Danh sách ngày
    pub labor: Option<LaborSummary>,
    /// Cần quyền xem Tiền khoán
    pub payroll: Option<PayrollSummary>,
    /// Cần quyền xem Nhật ký canh tác
    pub farming: Option<FarmingSummary>,
    /// Vật tư sắp hết, cần quyền xem Kho
    #[serde(rename = "lowSupplies")]
    pub low_supplies: Option<Vec<Supply>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillSummary {
    pub id: Uuid,
    pub name: String,
    /// Vị trí trên bản đồ. Trống là chưa vẽ
    pub map_number: Option<i16>,
    /// Số lô đang dùng. 0 là đồi chưa canh tác
    pub active_plot_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaborSummary {
    /// Danh sách ngày hôm nay, không có tiền
    pub today: Vec<DayItem>,
    pub daily_counts: Vec<DailyCount>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FarmingSummary {
    /// Nhật ký mới nhất
    pub recent_logs: Vec<FarmLog>,
    /// Lô đang cách ly thuốc
    pub quarantines: Vec<Quarantine>,
}

/// Số thợ có điểm danh vào trong một ngày. Một thợ vào nhiều lần vẫn là một.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyCount {
    pub date: NaiveDate,
    pub worker_count: i64,
}

/// Chỉ đếm số việc, không cộng tiền.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PayrollSummary {
    /// Việc chưa điền tiền
    pub unpriced_count: i64,
    /// Việc đã xong, chưa thanh toán
    pub unpaid_count: i64,
}
