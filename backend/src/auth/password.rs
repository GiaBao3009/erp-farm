use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::{sync::Semaphore, task::spawn_blocking};

use crate::error::AppError;

// Mỗi lần băm tốn khoảng 19 MB RAM, giới hạn số lần chạy cùng lúc để server nhỏ không hết RAM
static HASH_SLOTS: Semaphore = Semaphore::const_new(4);

pub fn validate(password: &str) -> Result<(), AppError> {
    match password.chars().count() {
        8..=128 => Ok(()),
        _ => Err(AppError::validation("Mật khẩu phải từ 8 đến 128 ký tự")),
    }
}

pub async fn hash(password: String) -> Result<String, AppError> {
    run(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash: PasswordHash| hash.to_string())
            .map_err(|error| AppError::Internal(error.to_string()))
    })
    .await?
}

/// `hash` là `None` khi không có tài khoản: vẫn băm để thời gian trả lời như nhau,
/// người ngoài không dò được số điện thoại nào có tài khoản.
pub async fn verify(password: String, hash: Option<String>) -> Result<bool, AppError> {
    let Some(expected) = hash else {
        self::hash(password).await?;
        return Ok(false);
    };
    run(move || {
        let expected =
            PasswordHash::new(&expected).map_err(|error| AppError::Internal(error.to_string()))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &expected)
            .is_ok())
    })
    .await?
}

async fn run<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, AppError> {
    let _slot = HASH_SLOTS
        .acquire()
        .await
        .map_err(|error| AppError::Internal(error.to_string()))?;
    spawn_blocking(work)
        .await
        .map_err(|error| AppError::Internal(error.to_string()))
}
