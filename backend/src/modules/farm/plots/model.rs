use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hill {
    pub id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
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
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct HillWithPlots {
    #[serde(flatten)]
    pub hill: Hill,
    pub plots: Vec<Plot>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HillInput {
    pub name: String,
    pub area_ha: Option<Decimal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlotInput {
    pub hill_id: Uuid,
    pub name: String,
    pub area_ha: Option<Decimal>,
    pub tree_count: Option<i32>,
    pub planting_year: Option<i32>,
    pub is_active: bool,
}
