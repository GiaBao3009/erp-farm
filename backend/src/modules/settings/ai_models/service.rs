use sqlx::PgPool;

use super::{
    model::{AI_TASKS, AiModel, AiModelInput, AiSettings, AiTask},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::ai::assistant::client::GeminiClient,
    shared::audit::{self, AuditEntry},
};

/// Hy chọn loại rẻ nhất. Google chỉ cho dự án cũ dùng 2.5 Flash-Lite, dự án mới dùng bản 3.5.
const DEFAULT_MODEL: &str = "gemini-3.5-flash-lite";

pub async fn get(db: &PgPool, ai: &GeminiClient) -> Result<AiSettings, AppError> {
    Ok(AiSettings {
        is_enabled: ai.is_enabled(),
        models: list(db).await?,
        available: ai.list_models().await,
    })
}

/// Model đang chọn cho một loại việc.
pub async fn model_for(db: &PgPool, task: AiTask) -> Result<String, AppError> {
    let models = list(db).await?;
    Ok(models
        .into_iter()
        .find(|item| item.task == task)
        .map_or_else(|| DEFAULT_MODEL.into(), |item| item.model))
}

pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    task: AiTask,
    input: AiModelInput,
) -> Result<(), AppError> {
    // Bước 1: Tên model nằm trong địa chỉ gọi Google nên chỉ nhận chữ, số, dấu chấm, gạch ngang
    let model = input.model.trim();
    let is_valid = model.starts_with("gemini-")
        && model.len() <= 80
        && model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'));
    if !is_valid {
        return Err(AppError::validation(
            "Tên model phải bắt đầu bằng gemini-, ví dụ gemini-3.5-flash-lite",
        ));
    }

    // Bước 2: Lưu và ghi lịch sử chỉnh sửa
    let before = model_for(db, task).await?;
    let mut tx = db.begin().await?;
    let id = repo::save(&mut *tx, task, model).await?;
    let entry = AuditEntry {
        user_id: actor.id,
        action: "update",
        entity: "ai_models",
        entity_id: id,
        before: Some(serde_json::json!({ "task": task, "model": before })),
        after: Some(serde_json::json!({ "task": task, "model": model })),
    };
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(())
}

async fn list(db: &PgPool) -> Result<Vec<AiModel>, AppError> {
    let saved = repo::list(db).await?;
    Ok(AI_TASKS
        .iter()
        .map(|&task| AiModel {
            task,
            model: saved
                .iter()
                .find(|item| item.task == task)
                .map_or_else(|| DEFAULT_MODEL.into(), |item| item.model.clone()),
        })
        .collect())
}
