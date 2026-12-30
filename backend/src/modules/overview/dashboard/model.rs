use std::sync::Arc;

use chrono::NaiveDate;
use serde::Serialize;
use uuid::Uuid;

use crate::modules::{
    capital::{ledger::model::Loan, payables::model::Payable},
    farm::{
        farm_logs::model::{Quarantine, RecentWork, TimelineWork},
        guides::model::Suggestion,
    },
    incidents::reports::model::OpenIncident,
    labor::attendance::model::DayItem,
    warehouse::stock::model::Supply,
    weather::forecast::client::Location,
};

/// Số liệu màn hình Tổng quan. Phần người dùng không được xem thì trống.
#[derive(Debug, Serialize)]
pub struct Dashboard {
    /// Hôm nay theo giờ Việt Nam
    pub date: NaiveDate,
    pub hills: Vec<HillSummary>,
    /// Tọa độ vườn để chỉ đường. Trống là chưa khai báo trong `.env`
    pub location: Option<Location>,
    /// Khóa ArcGIS để trình duyệt tải ảnh vệ tinh. Trống thì bản đồ chỉ có hình vẽ
    #[serde(rename = "imageryKey")]
    pub imagery_key: Option<Arc<str>>,
    /// Cần quyền xem Danh sách ngày
    pub labor: Option<LaborSummary>,
    /// Cần quyền xem Tiền khoán
    pub payroll: Option<PayrollSummary>,
    /// Vật tư sắp hết, cần quyền xem Kho
    #[serde(rename = "lowSupplies")]
    pub low_supplies: Option<Vec<Supply>>,
    /// Việc nên làm theo Cẩm nang, cần quyền xem Cẩm nang
    pub suggestions: Option<Vec<Suggestion>>,
    /// Số đồi có việc nên làm trong gợi ý AI tự soạn sáng thứ Hai, cần quyền xem Cẩm nang
    #[serde(rename = "weeklyAdviceCount")]
    pub weekly_advice_count: Option<usize>,
    /// Sự cố chưa xử lý, cần quyền xem Sự cố
    #[serde(rename = "openIncidents")]
    pub open_incidents: Option<Vec<OpenIncident>>,
    /// Đồi đang cách ly thuốc, cần quyền xem Nhật ký canh tác
    pub quarantines: Option<Vec<Quarantine>>,
    /// Khoản vay sắp đáo hạn hoặc quá hạn, cần quyền xem Tài chính
    #[serde(rename = "loansDue")]
    pub loans_due: Option<Vec<Loan>>,
    /// Khoản hẹn trả sắp tới hoặc quá hẹn, cần quyền xem Còn phải trả
    #[serde(rename = "payablesDue")]
    pub payables_due: Option<Vec<Payable>>,
}

/// Lịch sử việc đã làm trong pop-up ở Tổng quan.
#[derive(Debug, Serialize)]
pub struct History {
    pub date: NaiveDate,
    /// Mỗi loại việc một dòng
    pub recent: Vec<RecentWork>,
    pub timeline: Vec<TimelineWork>,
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
    /// Mỗi người một lần: thợ khoán đã vào làm mà chưa xong, cộng người làm tháng hôm nay
    /// được chấm cả ngày hoặc nửa ngày (Hy chốt 30/12/2026)
    pub people_count: i64,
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
