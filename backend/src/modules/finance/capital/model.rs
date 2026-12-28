use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum CapitalKind {
    Contribution,
    Loan,
    LoanRepayment,
    LoanInterest,
    Investment,
    Deposit,
    DepositWithdrawal,
    DepositInterest,
    Advance,
    AdvanceReturn,
}

#[derive(Debug, Deserialize)]
pub struct CapitalFilter {
    pub kind: Option<CapitalKind>,
}

/// Một khoản thu chi vốn. Tiền là chuỗi để không sai số.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapitalEntry {
    pub id: Uuid,
    pub kind: CapitalKind,
    pub entered_on: NaiveDate,
    pub amount: Decimal,
    /// Tên người hoặc ngân hàng
    pub party: String,
    pub note: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapitalInput {
    pub request_id: Uuid,
    pub kind: CapitalKind,
    pub entered_on: NaiveDate,
    pub amount: Decimal,
    pub party: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Serialize)]
pub struct KindTotal {
    pub kind: CapitalKind,
    pub amount: Decimal,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapitalSummary {
    /// Chỉ có những loại đã ghi ít nhất một khoản
    pub totals: Vec<KindTotal>,
    pub loan_left: Decimal,
    pub deposit_left: Decimal,
    pub advance_left: Decimal,
}
