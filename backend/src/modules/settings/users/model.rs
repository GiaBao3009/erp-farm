use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: Uuid,
    pub phone: String,
    pub full_name: String,
    pub is_active: bool,
    pub must_change_password: bool,
    /// Tên các nhóm quyền của người này
    pub groups: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserInput {
    pub phone: String,
    pub full_name: String,
    pub password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserInput {
    pub phone: String,
    pub full_name: String,
    pub is_active: bool,
}

#[derive(Deserialize)]
pub struct ResetPasswordInput {
    pub password: String,
}
