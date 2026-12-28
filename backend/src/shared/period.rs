use chrono::{Datelike, Days, Months, NaiveDate};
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

    /// Kỳ liền trước cùng loại: ngày, tháng, năm. Khoảng ngày tự chọn thì không có kỳ trước.
    pub fn previous(self) -> Option<Self> {
        let Self { from, to } = self;
        if from == to {
            let day = from.checked_sub_days(Days::new(1))?;
            return Some(Self { from: day, to: day });
        }
        let months = [1, 12].into_iter().find(|count| {
            from.day() == 1
                && (*count == 1 || from.month() == 1)
                && from.checked_add_months(Months::new(*count)) == to.succ_opt()
        })?;
        Some(Self {
            from: from.checked_sub_months(Months::new(months))?,
            to: from.pred_opt()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn period(from: &str, to: &str) -> Period {
        Period {
            from: from.parse().unwrap(),
            to: to.parse().unwrap(),
        }
    }

    #[test]
    fn previous_period_has_the_same_kind() {
        let cases = [
            ("2026-03-01", "2026-03-01", "2026-02-28", "2026-02-28"),
            ("2026-03-01", "2026-03-31", "2026-02-01", "2026-02-28"),
            ("2026-01-01", "2026-01-31", "2025-12-01", "2025-12-31"),
            ("2026-01-01", "2026-12-31", "2025-01-01", "2025-12-31"),
        ];
        for (from, to, previous_from, previous_to) in cases {
            let previous = period(from, to).previous().unwrap();
            assert_eq!(previous.from.to_string(), previous_from);
            assert_eq!(previous.to.to_string(), previous_to);
        }
        assert!(period("2026-01-05", "2026-02-04").previous().is_none());
    }
}
