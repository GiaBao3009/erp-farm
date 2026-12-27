#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PageQuery {
    pub page: i64,
    pub page_size: i64,
}

impl Default for PageQuery {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

impl PageQuery {
    pub fn limit(&self) -> i64 {
        self.page_size.clamp(1, 100)
    }

    pub fn offset(&self) -> i64 {
        (self.page.max(1) - 1).saturating_mul(self.limit())
    }
}

/// Một trang kết quả. `has_more` cho biết còn trang sau hay không, không cần đếm cả bảng.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub has_more: bool,
}

impl<T> Page<T> {
    /// `rows` phải được đọc với `LIMIT limit + 1`: dòng dư cho biết còn trang sau.
    pub fn from_rows(mut rows: Vec<T>, limit: i64) -> Self {
        let limit = usize::try_from(limit).unwrap_or(0);
        let has_more = rows.len() > limit;
        rows.truncate(limit);
        Self {
            items: rows,
            has_more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Page, PageQuery};

    #[test]
    fn page_size_is_limited() {
        let page = |page, page_size| PageQuery { page, page_size };

        assert_eq!(page(1, 1000).limit(), 100);
        assert_eq!(page(1, 0).limit(), 1);
        assert_eq!(page(3, 20).offset(), 40);
        assert_eq!(page(-5, 20).offset(), 0);
    }

    #[test]
    fn extra_row_means_there_is_another_page() {
        let full = Page::from_rows(vec![1, 2, 3], 2);
        assert_eq!((full.items, full.has_more), (vec![1, 2], true));

        let last = Page::from_rows(vec![1, 2], 2);
        assert_eq!((last.items, last.has_more), (vec![1, 2], false));
    }
}
