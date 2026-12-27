use crate::error::AppError;

/// Đưa số điện thoại về dạng `0xxxxxxxxx`. Nhận cả `+84`, khoảng trắng, dấu chấm, gạch.
pub fn normalize(input: &str) -> Result<String, AppError> {
    let compact: String = input
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-'))
        .collect();
    let phone = match compact.strip_prefix("+84") {
        Some(rest) => format!("0{rest}"),
        None => compact,
    };

    let valid =
        phone.len() == 10 && phone.starts_with('0') && phone.bytes().all(|b| b.is_ascii_digit());
    if valid {
        Ok(phone)
    } else {
        Err(AppError::validation(
            "Số điện thoại phải có 10 số, bắt đầu bằng 0",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn accepts_common_formats() {
        for input in ["0912345678", "+84912345678", "0912 345 678", "0912.345-678"] {
            assert_eq!(normalize(input).ok().as_deref(), Some("0912345678"));
        }
    }

    #[test]
    fn rejects_invalid_numbers() {
        for input in ["", "912345678", "09123456789", "09123abc78"] {
            assert!(normalize(input).is_err(), "{input}");
        }
    }
}
