use chrono::{Datelike, Months, NaiveDate};
use serde::Deserialize;

use crate::error::AppError;

/// Một tháng trên URL hoặc trong body: ngày bất kỳ trong tháng, `2026-12-01`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MonthQuery {
    pub month: NaiveDate,
}

/// Ngày đầu tháng này và ngày đầu tháng sau.
pub fn month_bounds(date: NaiveDate) -> Result<(NaiveDate, NaiveDate), AppError> {
    let start = date.with_day(1);
    let next = start.and_then(|day| day.checked_add_months(Months::new(1)));
    start
        .zip(next)
        .ok_or_else(|| AppError::validation("Tháng không hợp lệ"))
}

#[cfg(test)]
mod tests {
    use super::month_bounds;

    #[test]
    fn december_ends_in_next_year() {
        let day = |text: &str| text.parse().unwrap();
        let bounds = month_bounds(day("2026-12-28")).unwrap();
        assert_eq!(bounds, (day("2026-12-01"), day("2027-01-01")));
    }
}
