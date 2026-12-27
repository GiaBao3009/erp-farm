use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::permission::{Permissions, ScreenPermissions};

/// Người đang gọi API.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: Uuid,
    pub phone: String,
    pub full_name: String,
    pub must_change_password: bool,
    pub permissions: Permissions,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub id: Uuid,
    pub phone: String,
    pub full_name: String,
    pub must_change_password: bool,
    pub permissions: ScreenPermissions,
}

impl From<CurrentUser> for Me {
    fn from(user: CurrentUser) -> Self {
        Self {
            id: user.id,
            phone: user.phone,
            full_name: user.full_name,
            must_change_password: user.must_change_password,
            permissions: user.permissions.screens,
        }
    }
}

#[derive(Deserialize)]
pub struct LoginInput {
    pub phone: String,
    pub password: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

pub struct SessionUser {
    pub id: Uuid,
    pub phone: String,
    pub full_name: String,
    pub must_change_password: bool,
}

pub struct LoginAttempt {
    pub id: Uuid,
    pub password_hash: String,
}
