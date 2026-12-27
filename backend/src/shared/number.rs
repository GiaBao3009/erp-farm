use rust_decimal::Decimal;

use crate::error::AppError;

const MAX: i64 = 999_999_999_999;

/// Số phải lớn hơn 0, không quá lớn và không quá `max_scale` chữ số lẻ.
/// Chặn số lẻ dư ở đây, nếu không DB tự làm tròn và số lưu khác số người dùng nhập.
pub fn validate_positive(value: Decimal, max_scale: u32, label: &str) -> Result<Decimal, AppError> {
    let value = value.normalize();
    if value <= Decimal::ZERO || value > Decimal::from(MAX) {
        return Err(AppError::validation(format!(
            "{label} phải lớn hơn 0 và nhỏ hơn 1.000 tỷ"
        )));
    }
    if value.scale() > max_scale {
        return Err(AppError::validation(format!(
            "{label} chỉ được có tối đa {max_scale} chữ số lẻ"
        )));
    }
    Ok(value)
}
