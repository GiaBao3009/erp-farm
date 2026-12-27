use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::screen::{self, Action, SCREENS, Screen};
use crate::error::AppError;

/// 4 quyền của một màn hình.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionSet {
    pub view: bool,
    pub create: bool,
    pub update: bool,
    pub delete: bool,
}

impl ActionSet {
    pub fn allows(&self, action: Action) -> bool {
        match action {
            Action::View => self.view,
            Action::Create => self.create,
            Action::Update => self.update,
            Action::Delete => self.delete,
        }
    }

    fn supported_by(screen: &Screen) -> Self {
        let has = |action| screen.actions.contains(&action);
        Self {
            view: has(Action::View),
            create: has(Action::Create),
            update: has(Action::Update),
            delete: has(Action::Delete),
        }
    }

    fn is_subset_of(&self, other: &Self) -> bool {
        (!self.view || other.view)
            && (!self.create || other.create)
            && (!self.update || other.update)
            && (!self.delete || other.delete)
    }
}

/// Quyền theo mã màn hình.
pub type ScreenPermissions = BTreeMap<String, ActionSet>;

/// Quyền gộp từ mọi nhóm của một người.
#[derive(Debug, Clone, Default)]
pub struct Permissions {
    pub is_admin: bool,
    pub screens: ScreenPermissions,
}

impl Permissions {
    pub fn admin() -> Self {
        let screens = SCREENS
            .iter()
            .map(|screen| (screen.code.to_string(), ActionSet::supported_by(screen)))
            .collect();
        Self {
            is_admin: true,
            screens,
        }
    }

    pub fn allows(&self, code: &str, action: Action) -> bool {
        self.screens.get(code).is_some_and(|set| set.allows(action))
    }

    /// Có đủ mọi quyền trong `other`. Dùng để chặn việc cấp hoặc sửa thứ mạnh hơn mình.
    pub fn covers(&self, other: &Self) -> bool {
        self.is_admin || (!other.is_admin && self.covers_screens(&other.screens))
    }

    pub fn covers_screens(&self, screens: &ScreenPermissions) -> bool {
        self.is_admin
            || screens.iter().all(|(code, set)| {
                set.is_subset_of(&self.screens.get(code).copied().unwrap_or_default())
            })
    }
}

/// Kiểm tra quyền gửi lên: mã màn hình có thật, quyền có nghĩa với màn hình đó,
/// và phải có Xem thì mới được Thêm/Sửa/Xóa. Bỏ các màn hình không được cấp quyền nào.
pub fn validate(screens: ScreenPermissions) -> Result<ScreenPermissions, AppError> {
    let mut valid = ScreenPermissions::new();
    for (code, set) in screens {
        let Some(screen) = screen::find(&code) else {
            return Err(AppError::validation(format!("Không có màn hình {code}")));
        };
        if !set.is_subset_of(&ActionSet::supported_by(screen)) {
            return Err(AppError::validation(format!(
                "Màn hình {code} không có quyền này"
            )));
        }
        if !set.view && set != ActionSet::default() {
            return Err(AppError::validation(
                "Phải có quyền Xem thì mới có quyền Thêm, Sửa, Xóa",
            ));
        }
        if set.view {
            valid.insert(code, set);
        }
    }
    Ok(valid)
}
