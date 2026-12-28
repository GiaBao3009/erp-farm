use crate::error::AppError;

/// Bỏ khoảng trắng hai đầu, không cho trống và không quá `max` ký tự.
pub fn validate_text(text: &str, max: usize, label: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > max {
        return Err(AppError::validation(format!(
            "{label} phải từ 1 đến {max} ký tự"
        )));
    }
    Ok(text.into())
}
