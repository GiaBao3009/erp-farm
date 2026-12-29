use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    modules::{labor::work_orders::model::PaidTotal, warehouse::stock::model::BoughtTotal},
    shared::money_source::PaidFrom,
};

/// Một khoản chi khác. Tiền là chuỗi để không sai số.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: Uuid,
    pub spent_on: NaiveDate,
    pub amount: Decimal,
    /// Mua cái gì
    pub note: String,
    pub paid_from: PaidFrom,
    /// Người trả hộ, trống là tiền của vườn
    pub payer: String,
    pub created_by_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub request_id: Uuid,
    pub spent_on: NaiveDate,
    pub amount: Decimal,
    pub note: String,
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
}

pub struct OtherTotal {
    pub amount: Decimal,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseSummary {
    pub total: Decimal,
    pub labor: PaidTotal,
    /// Lương nhân sự. Trống khi người xem không có quyền xem lương, `total` cũng không gồm lương
    pub salaries: Option<PaidTotal>,
    pub supplies: BoughtTotal,
    pub other_amount: Decimal,
    pub other_count: i64,
    /// Kỳ liền trước: tháng trước, năm trước, ngày trước
    pub previous_total: Option<Decimal>,
    /// Tăng giảm so với kỳ trước, phần trăm làm tròn. Trống khi kỳ trước không chi gì
    pub change_percent: Option<Decimal>,
}
