use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};
use uuid::Uuid;

use crate::{
    modules::{
        farm::farm_logs::model::FarmLogKind,
        labor::{attendance::model::DayItem, staff::model::StaffToday},
    },
    shared::photo::PhotoInput,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hill {
    pub id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
}

/// Tuổi cây theo số tháng, do hàm `tree_age_months` ở DB tính. Gửi FE dạng
/// `{ "yearNumber": 3, "years": 2, "months": 6 }`: đang năm thứ 3, được 2 năm 6 tháng.
#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(transparent)]
pub struct TreeAge(i32);

impl TreeAge {
    pub fn months(self) -> i32 {
        self.0
    }
}

impl Serialize for TreeAge {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (years, months) = (self.0 / 12, self.0 % 12);
        let mut age = serializer.serialize_struct("TreeAge", 3)?;
        age.serialize_field("yearNumber", &(years + 1))?;
        age.serialize_field("years", &years)?;
        age.serialize_field("months", &months)?;
        age.end()
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plot {
    pub id: Uuid,
    pub hill_id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
    pub tree_count: Option<i32>,
    pub planting_year: Option<i32>,
    pub planting_month: Option<i32>,
    /// Trống khi chưa đủ tháng và năm trồng
    pub age: Option<TreeAge>,
    pub is_active: bool,
}

/// Hy bỏ phần lô trên màn hình 28/12/2026: mỗi đồi có đúng một lô, chỉ để việc, nhật ký, kho gắn vào.
#[derive(Debug, Serialize)]
pub struct HillWithPlots {
    #[serde(flatten)]
    pub hill: Hill,
    pub plots: Vec<Plot>,
}

/// Một đồi trong danh sách.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HillSummary {
    #[serde(flatten)]
    pub hill: HillWithPlots,
    /// Số cây chết chưa trồng dặm
    pub missing_total: i64,
    /// Dòng nhật ký mới nhất, không tính dòng đã hủy. Trống là chưa ghi, hoặc không được xem nhật ký
    pub last_log: Option<LastLog>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastLog {
    #[serde(skip)]
    pub hill_id: Uuid,
    pub kind: FarmLogKind,
    pub note: String,
    pub done_on: NaiveDate,
}

/// Hôm nay ai đang làm gì, FE xếp vào từng đồi theo `plotId`.
#[derive(Debug, Serialize)]
pub struct PlotsToday {
    /// Thợ khoán
    pub workers: Vec<DayItem>,
    /// Quản lý vườn, kỹ thuật
    pub staff: Vec<StaffToday>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HillInput {
    pub name: String,
    pub area_ha: Option<Decimal>,
    pub tree_count: Option<i32>,
    pub planting_year: Option<i32>,
    /// Từ 1 đến 12. Có tháng thì phải có năm
    pub planting_month: Option<i32>,
    /// `false`: chưa canh tác, không chọn được khi giao việc
    pub is_active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum TreeChangeKind {
    /// Cây chết: bớt cây đang sống
    Dead,
    /// Trồng dặm: thêm cây đang sống
    Replanted,
}

/// Một dòng trong sổ cây.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeChange {
    pub id: Uuid,
    pub plot_id: Uuid,
    pub kind: TreeChangeKind,
    pub quantity: i32,
    pub changed_on: NaiveDate,
    pub note: String,
    /// Cây ở đâu trong đồi, ví dụ "Hàng 3 cây 12". Dòng trồng dặm lấy theo dòng cây chết
    pub place: String,
    pub has_photo: bool,
    /// Trồng dặm thay cho dòng cây chết nào
    pub dead_change_id: Option<Uuid>,
    /// Dòng cây chết: còn bao nhiêu cây chưa dặm. Dòng trồng dặm: 0
    pub missing: i32,
    pub created_by_name: String,
}

/// Sổ cây của một đồi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeBook {
    pub hill_name: String,
    /// Số cây đang sống. Trống là chưa ghi số cây của đồi
    pub tree_count: Option<i32>,
    pub dead_total: i64,
    pub replanted_total: i64,
    pub missing_total: i64,
    /// Những chỗ cây chết chưa dặm đủ, mới nhất đứng trước
    pub missing: Vec<TreeChange>,
    /// Mới nhất đứng trước
    pub changes: Vec<TreeChange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeChangeInput {
    pub request_id: Uuid,
    pub plot_id: Uuid,
    pub kind: TreeChangeKind,
    pub quantity: i32,
    pub changed_on: NaiveDate,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub place: String,
    pub photo: Option<PhotoInput>,
    pub dead_change_id: Option<Uuid>,
}

/// Số cây của một đồi, cho Hỏi AI.
pub struct HillTrees {
    pub hill_name: String,
    /// Đang sống. Trống là chưa ghi số cây
    pub alive: Option<i32>,
    pub dead: i64,
    pub missing: i64,
}
