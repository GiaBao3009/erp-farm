use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::money_source::PaidFrom;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum PayableKind {
    Land,
    Asset,
    /// Vật tư mua chịu, chỉ sinh ra từ phiếu nhập kho
    Supply,
    /// Việc khác: khi trả mới tính vào Chi phí khác
    Other,
}

/// Một khoản còn phải trả. Còn lại = số tiền - các lần đã trả.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payable {
    pub id: Uuid,
    pub kind: PayableKind,
    /// Trả cho ai
    pub party: String,
    pub amount: Decimal,
    pub paid: Decimal,
    pub left: Decimal,
    pub incurred_on: NaiveDate,
    pub due_on: Option<NaiveDate>,
    /// Còn mấy ngày tới hẹn, số âm là quá hẹn. Trống khi không hẹn ngày
    pub days_left: Option<i32>,
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct PayableList {
    /// Tổng còn phải trả của mọi khoản
    pub left: Decimal,
    pub items: Vec<Payable>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayableInput {
    pub request_id: Uuid,
    pub kind: PayableKind,
    pub party: String,
    pub amount: Decimal,
    pub incurred_on: NaiveDate,
    pub due_on: Option<NaiveDate>,
    #[serde(default)]
    pub note: String,
}

/// Một lần trả.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentInput {
    pub request_id: Uuid,
    pub paid_on: NaiveDate,
    pub amount: Decimal,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
}

/// Người bán và ngày hẹn trả của một phiếu nhập mua chịu.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditInput {
    pub seller: String,
    pub due_on: Option<NaiveDate>,
}
