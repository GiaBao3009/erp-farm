use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{ChangePasswordInput, CurrentUser, LoginInput},
    password,
    permission::Permissions,
    repo,
};
use crate::{
    error::AppError,
    shared::{
        audit::{self, AuditEntry},
        phone,
    },
};

pub const SESSION_DAYS: i32 = 30;

/// Trả về token để đặt vào cookie.
pub async fn login(db: &PgPool, input: LoginInput) -> Result<String, AppError> {
    // Bước 1: So mật khẩu
    let phone = phone::normalize(&input.phone)?;
    let attempt = repo::start_login(db, &phone).await?;
    let hash = attempt.as_ref().map(|user| user.password_hash.clone());
    let is_valid = password::verify(input.password, hash).await?;
    let Some(user) = attempt.filter(|_| is_valid) else {
        return Err(AppError::LoginFailed);
    };

    // Bước 2: Tạo phiên đăng nhập
    let token = new_token()?;
    let mut tx = db.begin().await?;
    repo::clear_failed_logins(&mut *tx, user.id).await?;
    repo::delete_expired_sessions(&mut *tx).await?;
    repo::insert_session(&mut *tx, user.id, &hash_token(&token), SESSION_DAYS).await?;
    tx.commit().await?;

    Ok(token)
}

pub async fn logout(db: &PgPool, token: &str) -> Result<(), AppError> {
    Ok(repo::delete_session(db, &hash_token(token)).await?)
}

pub async fn find_current_user(db: &PgPool, token: &str) -> Result<Option<CurrentUser>, AppError> {
    let Some(user) = repo::find_session_user(db, &hash_token(token)).await? else {
        return Ok(None);
    };
    Ok(Some(CurrentUser {
        permissions: load_permissions(db, user.id).await?,
        id: user.id,
        phone: user.phone,
        full_name: user.full_name,
        must_change_password: user.must_change_password,
    }))
}

/// Phiên đang dùng, để gắn điện thoại nhận tin vào đúng lần đăng nhập đó.
pub async fn find_session_id(db: &PgPool, token: &str) -> Result<Option<Uuid>, AppError> {
    Ok(repo::find_session_id(db, &hash_token(token)).await?)
}

pub async fn load_permissions(db: &PgPool, user_id: Uuid) -> Result<Permissions, AppError> {
    if repo::is_admin(db, user_id).await? {
        return Ok(Permissions::admin());
    }
    Ok(Permissions {
        is_admin: false,
        screens: repo::list_user_permissions(db, user_id).await?,
    })
}

/// Đổi mật khẩu của chính mình. Đăng xuất mọi thiết bị, trả token mới cho thiết bị đang dùng.
pub async fn change_password(
    db: &PgPool,
    user: &CurrentUser,
    input: ChangePasswordInput,
) -> Result<String, AppError> {
    // Bước 1: Validate
    password::validate(&input.new_password)?;
    if input.new_password == input.current_password {
        return Err(AppError::validation("Mật khẩu mới phải khác mật khẩu cũ"));
    }
    let current_hash = repo::find_password_hash(db, user.id).await?;
    if !password::verify(input.current_password, Some(current_hash)).await? {
        return Err(AppError::validation("Mật khẩu hiện tại không đúng"));
    }

    // Bước 2: Lưu mật khẩu mới, thay phiên đăng nhập
    let new_hash = password::hash(input.new_password).await?;
    let token = new_token()?;
    let mut tx = db.begin().await?;
    repo::update_password(&mut *tx, user.id, &new_hash, false).await?;
    repo::delete_user_sessions(&mut *tx, user.id).await?;
    repo::insert_session(&mut *tx, user.id, &hash_token(&token), SESSION_DAYS).await?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: user.id,
            action: "change_password",
            entity: "users",
            entity_id: user.id,
            before: None,
            after: None,
        },
    )
    .await?;
    tx.commit().await?;

    Ok(token)
}

/// Chạy lúc khởi động. Chỉ tạo khi database chưa có người dùng nào.
pub async fn create_first_admin(
    db: &PgPool,
    phone: &str,
    password: String,
) -> Result<bool, AppError> {
    if repo::has_users(db).await? {
        return Ok(false);
    }
    let phone = phone::normalize(phone)?;
    password::validate(&password)?;
    let hash = password::hash(password).await?;
    Ok(repo::insert_first_admin(db, &phone, &hash).await?)
}

fn new_token() -> Result<String, AppError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| AppError::Internal(error.to_string()))?;
    Ok(hex::encode(bytes))
}

fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
