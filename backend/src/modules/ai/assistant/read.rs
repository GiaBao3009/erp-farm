//! Đổi câu trả lời của AI thành bản nháp. AI có thể trả lời sai, nên chỗ nào không đúng thì bỏ
//! trống cho người dùng tự điền, không báo lỗi.
use chrono::NaiveDate;
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::model::{
    BillDraft, BillItemDraft, Draft, DraftContent, IncidentDraft, LabelDraft, SupplyDraft,
    TaskDraft,
};
use crate::modules::{
    farm::farm_logs::model::{FarmLogKind, FarmLogOptions},
    warehouse::stock::model::SupplyCategory,
};

const MAX_ITEMS: usize = 50;

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawDraft {
    kind: String,
    heard: Option<String>,
    hill: Option<String>,
    task: Option<RawTask>,
    incident: Option<RawIncident>,
    bill: Option<RawBill>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawTask {
    name: Option<String>,
    kind: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    workers: Vec<String>,
    note: Option<String>,
    supplies: Vec<RawSupply>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawSupply {
    supply: Option<usize>,
    quantity: Option<f64>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawIncident {
    description: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawBill {
    date: Option<String>,
    total: Option<f64>,
    items: Vec<RawItem>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawItem {
    name: String,
    category: String,
    supply: Option<usize>,
    quantity: Option<f64>,
    unit: Option<String>,
    unit_price: Option<f64>,
    amount: Option<f64>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawLabel {
    name: Option<String>,
    ingredients: Vec<String>,
    quarantine_days: Option<i32>,
}

/// `None` khi câu trả lời không đúng dạng đã hẹn.
pub fn read_draft(answer: Value, options: &FarmLogOptions) -> Option<Draft> {
    let raw: RawDraft = serde_json::from_value(answer).ok()?;
    let plot_id = raw.hill.and_then(|hill| find_plot(&hill, options));
    let content = match (raw.kind.as_str(), raw.task, raw.incident, raw.bill) {
        ("task", Some(task), ..) => DraftContent::Task(read_task(task, plot_id, options)),
        ("incident", _, Some(incident), _) => DraftContent::Incident(IncidentDraft {
            description: cut(incident.description, 500),
            plot_id,
        }),
        ("bill", .., Some(bill)) if !bill.items.is_empty() => {
            DraftContent::Bill(read_bill(bill, options))
        }
        _ => DraftContent::Unclear,
    };
    Some(Draft {
        heard: cut(raw.heard, 1000),
        content,
    })
}

pub fn read_label(answer: Value) -> Option<LabelDraft> {
    let raw: RawLabel = serde_json::from_value(answer).ok()?;
    let ingredients: Vec<String> = raw
        .ingredients
        .into_iter()
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty())
        .collect();
    Some(LabelDraft {
        name: cut(raw.name, 100),
        active_ingredients: cut(Some(ingredients.join(", ")), 300),
        quarantine_days: raw.quarantine_days.filter(|days| (1..=365).contains(days)),
    })
}

fn read_task(task: RawTask, plot_id: Option<Uuid>, options: &FarmLogOptions) -> TaskDraft {
    let mut supplies: Vec<SupplyDraft> = Vec::new();
    for item in task.supplies {
        let Some(supply_id) = find_supply(item.supply, options) else {
            continue;
        };
        if supplies.iter().all(|supply| supply.supply_id != supply_id) {
            supplies.push(SupplyDraft {
                supply_id,
                quantity: positive(item.quantity, 3),
            });
        }
    }
    TaskDraft {
        task_name: cut(task.name, 100),
        task_kind: task
            .kind
            .and_then(|kind| serde_json::from_value::<FarmLogKind>(Value::String(kind)).ok()),
        plot_id,
        start_date: read_date(task.start_date),
        end_date: read_date(task.end_date),
        worker_names: task
            .workers
            .into_iter()
            .map(|name| cut(Some(name), 100))
            .filter(|name| !name.is_empty())
            .take(MAX_ITEMS)
            .collect(),
        note: cut(task.note, 1000),
        supplies,
    }
}

fn read_bill(bill: RawBill, options: &FarmLogOptions) -> BillDraft {
    BillDraft {
        bought_on: read_date(bill.date),
        total: positive(bill.total, 0),
        items: bill
            .items
            .into_iter()
            .take(MAX_ITEMS)
            .map(|item| BillItemDraft {
                name: cut(Some(item.name), 100),
                category: serde_json::from_value(Value::String(item.category))
                    .unwrap_or(SupplyCategory::Other),
                supply_id: find_supply(item.supply, options),
                quantity: positive(item.quantity, 3),
                unit: cut(item.unit, 20),
                unit_price: positive(item.unit_price, 0),
                amount: positive(item.amount, 0),
            })
            .collect(),
    }
}

fn find_plot(hill: &str, options: &FarmLogOptions) -> Option<Uuid> {
    let hill = hill.trim().to_lowercase();
    options
        .plots
        .iter()
        .find(|plot| plot.hill_name.to_lowercase() == hill)
        .map(|plot| plot.id)
}

/// AI trả về số thứ tự trong danh sách đã gửi.
fn find_supply(number: Option<usize>, options: &FarmLogOptions) -> Option<Uuid> {
    options.supplies.get(number?).map(|supply| supply.id)
}

fn read_date(text: Option<String>) -> Option<NaiveDate> {
    text?.trim().parse().ok()
}

fn positive(value: Option<f64>, scale: u32) -> Option<Decimal> {
    Decimal::from_f64(value?)
        .map(|value| value.round_dp(scale).normalize())
        .filter(|value| *value > Decimal::ZERO)
}

fn cut(text: Option<String>, max: usize) -> String {
    text.unwrap_or_default().trim().chars().take(max).collect()
}
