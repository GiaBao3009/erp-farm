use chrono::NaiveDate;
use serde::Deserialize;

use crate::error::AppError;

/// Khoảng ngày trên URL, tính cả hai đầu.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Period {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

impl Period {
    pub fn validate(self) -> Result<Self, AppError> {
        if self.to < self.from {
            return Err(AppError::validation("Ngày cuối không được trước ngày đầu"));
        }
        Ok(self)
    }
}
