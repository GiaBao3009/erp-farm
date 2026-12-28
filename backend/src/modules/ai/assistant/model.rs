use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::{
    farm::farm_logs::model::FarmLogKind, warehouse::stock::model::SupplyCategory,
};

/// Nói, gõ hoặc chụp ảnh. Phải có ít nhất một thứ.
#[derive(Debug, Deserialize)]
pub struct DraftInput {
    #[serde(default)]
    pub text: String,
    /// WAV dạng base64
    pub audio: Option<String>,
    /// JPEG dạng base64
    pub photo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LabelInput {
    pub photo: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantOptions {
    pub is_enabled: bool,
    /// Vật tư trong Kho, để ghép dòng trên hóa đơn. Không có tiền
    pub supplies: Vec<SupplyOption>,
}

#[derive(Debug, Serialize)]
pub struct SupplyOption {
    pub id: Uuid,
    pub name: String,
    pub unit: String,
}

/// Bản nháp AI soạn, chưa lưu gì.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    /// AI nghe được gì, để người dùng đối chiếu
    pub heard: String,
    #[serde(flatten)]
    pub content: DraftContent,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DraftContent {
    Task(TaskDraft),
    Incident(IncidentDraft),
    Bill(BillDraft),
    /// Không hiểu người dùng muốn gì
    Unclear,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDraft {
    pub task_name: String,
    pub task_kind: Option<FarmLogKind>,
    pub plot_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub worker_names: Vec<String>,
    pub note: String,
    pub supplies: Vec<SupplyDraft>,
}

/// Chỉ gồm vật tư ghép được với Kho.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SupplyDraft {
    pub supply_id: Uuid,
    /// Trống là người dùng chưa nói lượng
    pub quantity: Option<Decimal>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncidentDraft {
    pub description: String,
    pub plot_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BillDraft {
    pub bought_on: Option<NaiveDate>,
    /// Tổng ghi trên hóa đơn, để so với tổng các dòng
    pub total: Option<Decimal>,
    pub items: Vec<BillItemDraft>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BillItemDraft {
    pub name: String,
    pub category: SupplyCategory,
    pub supply_id: Option<Uuid>,
    pub quantity: Option<Decimal>,
    pub unit: String,
    pub unit_price: Option<Decimal>,
    pub amount: Option<Decimal>,
}

/// Chữ đọc trên nhãn thuốc. Nhóm IRAC, FRAC thì app tra bảng, không lấy của AI.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelDraft {
    pub name: String,
    pub active_ingredients: String,
    pub quarantine_days: Option<i32>,
}

/// Hóa đơn người dùng đã xem lại và bấm Lưu.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BillInput {
    pub bought_on: NaiveDate,
    pub items: Vec<BillItemInput>,
}

#[derive(Debug, Deserialize)]
#[serde(
    tag = "target",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum BillItemInput {
    /// Vào Kho thành phiếu nhập có giá
    Stock {
        request_id: Uuid,
        /// Trống là vật tư chưa có trong Kho, tạo mới theo `name`, `category`, `unit`
        supply_id: Option<Uuid>,
        name: String,
        category: SupplyCategory,
        unit: String,
        quantity: Decimal,
        unit_price: Option<Decimal>,
    },
    /// Vào Chi phí khác
    Expense {
        request_id: Uuid,
        name: String,
        amount: Decimal,
    },
}
