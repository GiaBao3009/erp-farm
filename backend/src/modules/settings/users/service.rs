use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{CreateUserInput, ResetPasswordInput, UpdateUserInput, User},
    repo,
};
use crate::{
    auth::{self, model::CurrentUser, password},
    error::AppError,
    modules::settings::permission_groups,
    shared::{
        audit::{self, AuditEntry},
        pagination::PageQuery,
        phone,
    },
};

const DUPLICATE_PHONE: &str = "Số điện thoại này đã có tài khoản";

pub async fn list(db: &PgPool, page: &PageQuery) -> Result<Vec<User>, AppError> {
    Ok(repo::list(db, page.limit(), page.offset()).await?)
}

pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<User, AppError> {
    repo::find_by_id(db, id).await?.ok_or(AppError::NotFound)
}

/// Người mới chưa thuộc nhóm nào nên chưa có quyền gì, và phải đổi mật khẩu ở lần đăng nhập đầu.
pub async fn create(
    db: &PgPool,
    actor: &CurrentUser,
    input: CreateUserInput,
) -> Result<User, AppError> {
    // Bước 1: Validate
    let phone = phone::normalize(&input.phone)?;
    let full_name = validate_name(&input.full_name)?;
    password::validate(&input.password)?;
    let hash = password::hash(input.password).await?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let id = repo::insert(&mut *tx, &phone, full_name, &hash)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_PHONE))?;
    let user = repo::find_by_id(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "create",
            entity: "users",
            entity_id: id,
            before: None,
            after: audit::snapshot(&user)?,
        },
    )
    .await?;
    tx.commit().await?;

    Ok(user)
}

/// Sửa thông tin hoặc khóa/mở tài khoản. Khóa thì đăng xuất người đó khỏi mọi thiết bị.
pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: UpdateUserInput,
) -> Result<User, AppError> {
    // Bước 1: Validate
    let before = get_by_id(db, id).await?;
    ensure_can_manage(db, actor, id).await?;
    let phone = phone::normalize(&input.phone)?;
    let full_name = validate_name(&input.full_name)?;
    if id == actor.id && !input.is_active {
        return Err(AppError::validation("Không thể tự khóa tài khoản của mình"));
    }

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    repo::update(&mut *tx, id, &phone, full_name, input.is_active)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_PHONE))?;
    if !input.is_active {
        auth::delete_user_sessions(&mut *tx, id).await?;
        permission_groups::service::ensure_admin_remains(&mut tx).await?;
    }
    let after = repo::find_by_id(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "update",
            entity: "users",
            entity_id: id,
            before: audit::snapshot(&before)?,
            after: audit::snapshot(&after)?,
        },
    )
    .await?;
    tx.commit().await?;

    Ok(after)
}

/// Đặt lại mật khẩu khi người đó quên. Họ phải đổi lại ở lần đăng nhập sau.
pub async fn reset_password(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: ResetPasswordInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    get_by_id(db, id).await?;
    ensure_can_manage(db, actor, id).await?;
    if id == actor.id {
        return Err(AppError::validation(
            "Hãy dùng chức năng Đổi mật khẩu cho tài khoản của mình",
        ));
    }
    password::validate(&input.password)?;
    let hash = password::hash(input.password).await?;

    // Bước 2: Lưu, đăng xuất mọi thiết bị, ghi nhật ký (không ghi mật khẩu)
    let mut tx = db.begin().await?;
    auth::update_password(&mut *tx, id, &hash, true).await?;
    auth::delete_user_sessions(&mut *tx, id).await?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "reset_password",
            entity: "users",
            entity_id: id,
            before: None,
            after: None,
        },
    )
    .await?;
    tx.commit().await?;

    Ok(())
}

// Nếu không chặn, người chỉ có quyền Sửa người dùng có thể đặt lại mật khẩu của quản trị
// rồi đăng nhập bằng tài khoản đó.
async fn ensure_can_manage(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let target = auth::service::load_permissions(db, id).await?;
    if actor.permissions.covers(&target) {
        Ok(())
    } else {
        Err(AppError::Forbidden("Người này có quyền cao hơn bạn"))
    }
}

fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    match name.chars().count() {
        1..=100 => Ok(name),
        _ => Err(AppError::validation("Họ tên phải từ 1 đến 100 ký tự")),
    }
}
