use serde::Serialize;
use serde_json::Value;
use sqlx::PgExecutor;
use uuid::Uuid;

use crate::error::AppError;

pub struct AuditEntry<'a> {
    pub user_id: Uuid,
    pub action: &'a str,
    pub entity: &'a str,
    pub entity_id: Uuid,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// Ghi ai sửa gì, số cũ và số mới. Gọi trong cùng transaction với câu ghi dữ liệu.
/// Không đưa mật khẩu hay mã băm mật khẩu vào `before`/`after`.
pub async fn record(db: impl PgExecutor<'_>, entry: AuditEntry<'_>) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO audit_logs (user_id, action, entity, entity_id, before_data, after_data)
         VALUES ($1, $2, $3, $4, $5, $6)",
        entry.user_id,
        entry.action,
        entry.entity,
        entry.entity_id,
        entry.before,
        entry.after
    )
    .execute(db)
    .await?;
    Ok(())
}

pub fn snapshot(data: &impl Serialize) -> Result<Option<Value>, AppError> {
    serde_json::to_value(data)
        .map(Some)
        .map_err(|error| AppError::Internal(error.to_string()))
}
