use serde::{Deserialize, Serialize};

use crate::{error::AppError, shared::text::validate_text};

/// Tiền lấy từ đâu để trả.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum PaidFrom {
    Cash,
    #[default]
    Bank,
    /// Người góp vốn trả hộ bằng tiền túi, vườn nợ lại người đó
    Member,
    /// Mua chịu, chỉ có ở phiếu nhập kho
    Credit,
}

/// Trả về tên người trả hộ đã gọn lại. Tiền của vườn thì tên luôn trống.
pub fn validate_payer(paid_from: PaidFrom, payer: &str) -> Result<String, AppError> {
    match paid_from {
        PaidFrom::Cash | PaidFrom::Bank => Ok(String::new()),
        PaidFrom::Member => validate_text(payer, 100, "Tên người trả hộ"),
        PaidFrom::Credit => Err(AppError::validation(
            "Chỉ vật tư nhập kho mới ghi mua chịu được",
        )),
    }
}
