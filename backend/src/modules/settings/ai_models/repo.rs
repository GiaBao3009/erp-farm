use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{AiModel, AiTask};

pub async fn list(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<AiModel>> {
    sqlx::query_as!(
        AiModel,
        r#"SELECT task AS "task: AiTask", model FROM ai_models"#
    )
    .fetch_all(db)
    .await
}

pub async fn save(db: impl PgExecutor<'_>, task: AiTask, model: &str) -> sqlx::Result<Uuid> {
    sqlx::query_scalar!(
        "INSERT INTO ai_models (task, model) VALUES ($1, $2)
         ON CONFLICT (task) DO UPDATE SET model = EXCLUDED.model, updated_at = now()
         RETURNING id",
        task as AiTask,
        model
    )
    .fetch_one(db)
    .await
}
