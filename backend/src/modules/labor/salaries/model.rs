use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::money_source::PaidFrom;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum PayMethod {
    /// Lương tháng, nghỉ không trừ
    Monthly,
    /// Lương theo ngày công
    Daily,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rate {
    pub pay_method: PayMethod,
    pub pay_rate: Decimal,
}

pub struct RateRow {
    pub staff_id: Uuid,
    pub pay_method: PayMethod,
    pub pay_rate: Decimal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub staff_id: Uuid,
    pub month: NaiveDate,
    pub pay_method: PayMethod,
    pub pay_rate: Decimal,
    pub worked_days: Decimal,
    pub amount: Decimal,
    pub paid_on: NaiveDate,
    pub paid_from: PaidFrom,
    pub payer: String,
}

/// Lương một người trong tháng. Tháng đã trả thì mọi số lấy từ lần trả đó.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Salary {
    pub staff_id: Uuid,
    pub name: String,
    pub position: String,
    pub worked_days: Decimal,
    /// Trống khi chưa đặt mức lương
    pub pay_method: Option<PayMethod>,
    pub pay_rate: Option<Decimal>,
    pub amount: Option<Decimal>,
    pub paid_on: Option<NaiveDate>,
    /// Chỉ có khi chưa trả, lương tháng, vào làm hoặc nghỉ hẳn giữa tháng
    pub part: Option<MonthPart>,
}

/// Số ngày thuộc vườn trong một tháng không trọn, tính cả ngày vào và ngày nghỉ hẳn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthPart {
    pub days: i64,
    pub month_days: i64,
    /// Ngày vào làm, ngày nghỉ hẳn nếu nằm trong tháng này
    pub started_on: Option<NaiveDate>,
    pub ended_on: Option<NaiveDate>,
}

/// Lương một tháng của một người, cho thẻ Tiền công.
#[derive(Debug, Serialize)]
pub struct MonthSalary {
    pub month: NaiveDate,
    #[serde(flatten)]
    pub salary: Salary,
}

/// Phần lương trong thẻ Tiền công.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SalaryWages {
    /// Mọi tháng có chấm công mà chưa trả
    pub due: Vec<MonthSalary>,
    /// Đang làm mà chưa đặt mức lương
    pub unrated: Vec<UnratedStaff>,
    /// Các lần trả gần đây
    pub paid: Vec<MonthSalary>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnratedStaff {
    pub staff_id: Uuid,
    pub name: String,
    pub position: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SalaryReport {
    pub total: Decimal,
    pub paid: Decimal,
    pub unpaid: Decimal,
    pub items: Vec<Salary>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayInput {
    pub month: NaiveDate,
    pub paid_on: NaiveDate,
    /// Số tiền người bấm đang thấy. Khác số tính lại thì không trả
    pub amount: Decimal,
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
}
