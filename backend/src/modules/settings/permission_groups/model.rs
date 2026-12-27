use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::permission::ScreenPermissions;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionGroupSummary {
    pub id: Uuid,
    pub name: String,
    pub is_system: bool,
    pub user_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionGroup {
    pub id: Uuid,
    pub name: String,
    pub is_system: bool,
    pub user_ids: Vec<Uuid>,
    pub permissions: ScreenPermissions,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionGroupInput {
    pub name: String,
    pub user_ids: Vec<Uuid>,
    pub permissions: ScreenPermissions,
}

pub struct GroupRow {
    pub id: Uuid,
    pub name: String,
    pub is_system: bool,
}
