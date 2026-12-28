use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Guide, HillStageInput, Suggestion, Task, TaskInput},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::farm::farm_logs,
    shared::audit::{self, AuditEntry},
};

const DUPLICATE_TASK: &str = "Giai đoạn này đã có việc tên này";
const NO_STAGE: &str = "Không có giai đoạn này";

pub async fn get(db: &PgPool) -> Result<Guide, AppError> {
    Ok(Guide {
        stages: repo::list_stages(db).await?,
        tasks: repo::list_tasks(db).await?,
        hills: repo::list_hills(db).await?,
        progress: repo::list_progress(db).await?,
    })
}

/// Mỗi đồi lấy việc đầu tiên chưa làm và chưa giao trong giai đoạn đang chọn.
pub async fn suggestions(db: &PgPool) -> Result<Vec<Suggestion>, AppError> {
    let guide = get(db).await?;
    Ok(guide
        .hills
        .iter()
        .filter_map(|hill| {
            let stage = guide
                .stages
                .iter()
                .find(|stage| Some(stage.id) == hill.stage_id)?;
            let task = guide.tasks.iter().find(|task| {
                guide.progress.iter().any(|item| {
                    item.hill_id == hill.hill_id
                        && item.task_id == task.id
                        && item.done_count == 0
                        && !item.is_assigned
                })
            })?;
            Some(Suggestion {
                hill_id: hill.hill_id,
                hill_name: hill.hill_name.clone(),
                stage_name: stage.name.clone(),
                task_name: task.name.clone(),
                kind: task.kind,
            })
        })
        .collect())
}

pub async fn set_stage(
    db: &PgPool,
    actor: &CurrentUser,
    hill_id: Uuid,
    input: HillStageInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    if input.started_on > farm_logs::service::today(db).await? {
        return Err(AppError::validation("Ngày bắt đầu không được sau hôm nay"));
    }

    // Bước 2: Lưu và ghi lịch sử
    let mut tx = db.begin().await?;
    repo::lock_hill(&mut *tx, hill_id)
        .await?
        .ok_or(AppError::NotFound)?;
    let before = repo::find_stage(&mut *tx, hill_id).await?;
    repo::save_stage(&mut *tx, hill_id, &input)
        .await
        .map_err(|error| AppError::on_foreign_key(error, AppError::validation(NO_STAGE)))?;
    let entry = AuditEntry {
        user_id: actor.id,
        action: if before.is_some() { "update" } else { "create" },
        entity: "hill_stages",
        entity_id: hill_id,
        before: before.as_ref().map(audit::snapshot).transpose()?.flatten(),
        after: audit::snapshot(&input)?,
    };
    audit::record(&mut *tx, entry).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn create_task(
    db: &PgPool,
    actor: &CurrentUser,
    input: TaskInput,
) -> Result<Task, AppError> {
    let input = validate_task(input)?;
    let mut tx = db.begin().await?;
    let task = repo::insert_task(&mut *tx, &input)
        .await
        .map_err(task_error)?;
    record(&mut tx, actor, "create", None, Some(&task)).await?;
    tx.commit().await?;
    Ok(task)
}

pub async fn update_task(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: TaskInput,
) -> Result<Task, AppError> {
    let input = validate_task(input)?;
    let mut tx = db.begin().await?;
    let before = repo::lock_task(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let task = repo::update_task(&mut *tx, id, &input)
        .await
        .map_err(task_error)?;
    record(&mut tx, actor, "update", Some(&before), Some(&task)).await?;
    tx.commit().await?;
    Ok(task)
}

pub async fn remove_task(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::lock_task(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::delete_task(&mut *tx, id).await?;
    record(&mut tx, actor, "delete", Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

fn task_error(error: sqlx::Error) -> AppError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_foreign_key_violation())
    {
        return AppError::validation(NO_STAGE);
    }
    AppError::on_unique(error, DUPLICATE_TASK)
}

fn validate_task(input: TaskInput) -> Result<TaskInput, AppError> {
    let name = input.name.trim();
    // Tên dùng làm tên việc khi giao cho thợ nên cùng giới hạn với việc khoán
    if !(1..=100).contains(&name.chars().count()) {
        return Err(AppError::validation("Tên việc phải từ 1 đến 100 ký tự"));
    }
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    Ok(TaskInput {
        name: name.into(),
        note: note.into(),
        ..input
    })
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&Task>,
    after: Option<&Task>,
) -> Result<(), AppError> {
    let Some(saved) = after.or(before) else {
        return Ok(());
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "guide_tasks",
        entity_id: saved.id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}
