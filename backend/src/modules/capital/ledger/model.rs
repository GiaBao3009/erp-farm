use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::money_source::PaidFrom;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum CapitalKind {
    Contribution,
    Loan,
    LoanRepayment,
    LoanInterest,
    LandPurchase,
    AssetPurchase,
    Deposit,
    DepositWithdrawal,
    DepositInterest,
    Advance,
    AdvanceReturn,
    /// Người góp vốn trả hộ vườn bằng tiền túi
    MemberAdvance,
    /// Vườn trả lại tiền túi, hoặc trừ vào tiền góp vốn
    MemberAdvanceReturn,
    /// Thu khác: bán cá, bán đồ cũ
    OtherIncome,
    /// Trả tiền vật tư mua chịu. Tiền đó đã nằm trong Chi phí từ lúc nhập kho
    SupplierPayment,
    /// Rút ngân hàng ra tiền mặt
    CashWithdrawal,
    /// Nộp tiền mặt vào ngân hàng
    CashDeposit,
}

impl CapitalKind {
    /// Các loại tiền vào và tiền ra, không có loại chuyển chỗ giữ tiền.
    pub const ALL: [Self; 15] = [
        Self::Contribution,
        Self::Loan,
        Self::OtherIncome,
        Self::DepositInterest,
        Self::DepositWithdrawal,
        Self::AdvanceReturn,
        Self::MemberAdvance,
        Self::LandPurchase,
        Self::AssetPurchase,
        Self::LoanInterest,
        Self::LoanRepayment,
        Self::Deposit,
        Self::Advance,
        Self::MemberAdvanceReturn,
        Self::SupplierPayment,
    ];

    /// Khoản này làm tiền trong quỹ tăng lên. Còn lại là tiền ra.
    pub fn is_income(self) -> bool {
        matches!(
            self,
            Self::Contribution
                | Self::Loan
                | Self::OtherIncome
                | Self::DepositInterest
                | Self::DepositWithdrawal
                | Self::AdvanceReturn
                | Self::MemberAdvance
        )
    }

    /// Chỉ đổi chỗ giữ tiền, quỹ không tăng không giảm.
    pub fn is_transfer(self) -> bool {
        matches!(self, Self::CashWithdrawal | Self::CashDeposit)
    }

    /// Tên trên file Excel, trùng với chữ trên màn hình.
    pub fn label(self) -> &'static str {
        match self {
            Self::Contribution => "Góp vốn",
            Self::Loan => "Vay tiền",
            Self::LoanRepayment => "Trả nợ gốc",
            Self::LoanInterest => "Trả lãi vay",
            Self::LandPurchase => "Mua đất",
            Self::AssetPurchase => "Mua tài sản khác",
            Self::Deposit => "Gửi tiết kiệm",
            Self::DepositWithdrawal => "Rút tiết kiệm",
            Self::DepositInterest => "Lãi tiền gửi",
            Self::Advance => "Tạm ứng",
            Self::AdvanceReturn => "Hoàn tạm ứng",
            Self::MemberAdvance => "Ứng tiền túi",
            Self::MemberAdvanceReturn => "Trả lại tiền túi",
            Self::OtherIncome => "Thu khác",
            Self::SupplierPayment => "Trả tiền mua chịu",
            Self::CashWithdrawal => "Rút ngân hàng ra tiền mặt",
            Self::CashDeposit => "Nộp tiền mặt vào ngân hàng",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Direction {
    Income,
    Spending,
    /// Chuyển giữa tiền mặt và ngân hàng
    Transfer,
}

#[derive(Debug, Deserialize)]
pub struct BookFilter {
    /// Một loại ở Tài chính, hoặc `labor`, `salary`, `supply`, `expense`
    pub kind: Option<String>,
    pub direction: Option<Direction>,
}

/// Một dòng trong Sổ ghi: mọi lần tiền vào, tiền ra của vườn.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookLine {
    /// Khoản đã ghi, để mở đúng chỗ mà sửa. Dòng gộp thì trống
    pub id: Option<Uuid>,
    pub kind: String,
    pub direction: Direction,
    pub moved_on: NaiveDate,
    pub amount: Decimal,
    /// Tên người, ngân hàng, vật tư. Người xem không có quyền thì trống
    pub party: String,
    pub note: String,
    pub paid_from: PaidFrom,
    pub payer: String,
    /// Ngày đó quỹ tăng giảm bao nhiêu, cộng mọi dòng đúng bộ lọc kể cả dòng ở trang khác
    pub day_total: Decimal,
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
    pub paid_from: PaidFrom,
    /// Người trả hộ, trống là tiền của vườn
    pub payer: String,
    pub due_on: Option<NaiveDate>,
    pub annual_rate: Option<Decimal>,
    pub loan_id: Option<Uuid>,
    /// Trả cho một khoản còn nợ, sửa được số tiền nhưng không đổi được loại
    pub is_payable_payment: bool,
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
    /// Tiền vào: cất ở đâu. Tiền ra: lấy từ đâu
    #[serde(default)]
    pub paid_from: PaidFrom,
    #[serde(default)]
    pub payer: String,
    /// Chỉ khoản vay: ngày đáo hạn, lãi suất phần trăm một năm
    pub due_on: Option<NaiveDate>,
    pub annual_rate: Option<Decimal>,
    /// Chỉ khi trả nợ gốc: trả cho khoản vay nào
    pub loan_id: Option<Uuid>,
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
    /// Tiền còn trong quỹ tới hôm nay, bằng tiền mặt cộng ngân hàng
    pub fund_left: Decimal,
    pub cash_left: Decimal,
    pub bank_left: Decimal,
    /// Mọi khoản ở menu Chi phí từ trước tới nay, gồm cả lương, không gồm vật tư mua chịu
    pub farm_cost: Decimal,
    pub loan_left: Decimal,
    pub deposit_left: Decimal,
    pub advance_left: Decimal,
    /// Vườn còn nợ người trả hộ bằng tiền túi
    pub member_advance_left: Decimal,
    /// Từng người trả hộ, vườn còn nợ bao nhiêu
    pub member_debts: Vec<Member>,
    pub members: Vec<Member>,
    pub lenders: Vec<Lender>,
}

/// Tiền mặt và tiền ngân hàng.
pub struct Accounts {
    pub cash: Decimal,
    pub bank: Decimal,
    /// Tiền người góp vốn trả hộ, ghi thẳng ở khoản chi
    pub by_members: Decimal,
}

/// Một khoản vay và ngày phải trả.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Loan {
    pub id: Uuid,
    pub party: String,
    pub entered_on: NaiveDate,
    pub amount: Decimal,
    pub note: String,
    pub due_on: Option<NaiveDate>,
    pub annual_rate: Option<Decimal>,
    pub repaid: Decimal,
    pub left: Decimal,
    /// Còn mấy ngày tới hạn, số âm là quá hạn. Trống khi không có hạn
    pub days_left: Option<i32>,
}

/// Một người góp vốn.
#[derive(Debug, Serialize)]
pub struct Member {
    pub name: String,
    pub amount: Decimal,
}

/// Một người hoặc ngân hàng cho vay.
#[derive(Debug, Serialize)]
pub struct Lender {
    pub name: String,
    pub borrowed: Decimal,
    pub repaid: Decimal,
    pub left: Decimal,
    pub interest: Decimal,
}

/// Tiền vào, tiền ra trong một tháng.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthFlow {
    /// Tiền trong quỹ cuối ngày trước tháng này
    pub opening: Decimal,
    pub income: Decimal,
    pub spending: Decimal,
    pub closing: Decimal,
    pub totals: Vec<KindTotal>,
    pub farm_cost: Decimal,
}

/// File Excel dạng base64. `rows` là số dòng trong file được chọn để ghi, xem trước thì để trống.
#[derive(Debug, Deserialize)]
pub struct ImportInput {
    pub file: String,
    #[serde(default)]
    pub rows: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportStatus {
    New,
    /// Trong app đã có khoản cùng ngày, cùng số tiền
    Similar,
    Error,
    /// Đã nạp từ lần trước
    Saved,
}

/// Một dòng trong file Excel.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRow {
    /// Số dòng trong Excel
    pub row: usize,
    pub status: ImportStatus,
    /// Lỗi của dòng này, trống khi không lỗi
    pub message: String,
    pub entered_on: Option<NaiveDate>,
    pub kind: String,
    pub party: String,
    pub note: String,
    pub amount: Option<Decimal>,
    pub paid_from: PaidFrom,
    pub payer: String,
    pub due_on: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    /// Số dòng đã nạp từ trước, không nằm trong `rows`
    pub saved_count: usize,
    pub rows: Vec<ImportRow>,
}

/// Có mấy lần tiền vào hoặc ra cùng ngày, cùng số tiền.
pub struct MoveCount {
    pub moved_on: NaiveDate,
    pub amount: Decimal,
    pub count: i64,
}
