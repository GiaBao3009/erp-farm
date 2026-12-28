use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use crate::modules::{
    farm::guides::model::Suggestion, labor::attendance::model::DayItem,
    warehouse::stock::model::Supply, weather::forecast::client::Location,
};

/// Số liệu màn hình Tổng quan. Phần người dùng không được xem thì trống.
#[derive(Debug, Serialize)]
pub struct Dashboard {
    /// Hôm nay theo giờ Việt Nam
    pub date: NaiveDate,
    pub hills: Vec<HillSummary>,
    /// Tọa độ vườn để chỉ đường. Trống là chưa khai báo trong `.env`
    pub location: Option<Location>,
    /// Cần quyền xem Danh sách ngày
    pub labor: Option<LaborSummary>,
    /// Cần quyền xem Tiền khoán
    pub payroll: Option<PayrollSummary>,
    /// Vật tư sắp hết, cần quyền xem Kho
    #[serde(rename = "lowSupplies")]
    pub low_supplies: Option<Vec<Supply>>,
    /// Việc nên làm theo Cẩm nang, cần quyền xem Cẩm nang
    pub suggestions: Option<Vec<Suggestion>>,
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
