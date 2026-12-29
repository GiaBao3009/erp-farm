use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{HillStage, HillStageInput, Progress, Stage, Task, TaskInput, TreeGroup};
use crate::modules::farm::{farm_logs::model::FarmLogKind, plots::model::TreeAge};

pub async fn list_stages(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Stage>> {
    sqlx::query_as!(
        Stage,
        r#"SELECT id, name, tree_group AS "tree_group: TreeGroup"
           FROM guide_stages
           ORDER BY position"#
    )
    .fetch_all(db)
    .await
}

pub async fn list_tasks(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Task>> {
    sqlx::query_as!(
        Task,
        r#"SELECT t.id, t.stage_id, t.name, t.kind AS "kind: FarmLogKind", t.note
           FROM guide_tasks t
           JOIN guide_stages s ON s.id = t.stage_id
           ORDER BY s.position, t.position, t.id
           LIMIT 1000"#
    )
    .fetch_all(db)
    .await
}

/// Giai đoạn lấy từ view `hill_current_stages`: theo tuổi cây, hoặc theo người dùng chọn.
pub async fn list_hills(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<HillStage>> {
    sqlx::query_as!(
        HillStage,
        r#"SELECT h.id AS hill_id, h.name AS hill_name,
                  g.stage_id AS "stage_id?", g.started_on AS "started_on?",
                  g.is_by_age AS "is_by_age!", g.age_months AS "age?: TreeAge"
           FROM hills h
           JOIN hill_current_stages g ON g.hill_id = h.id
           WHERE EXISTS (SELECT 1 FROM plots p WHERE p.hill_id = h.id AND p.is_active)
           ORDER BY h.name, h.id
           LIMIT 200"#
    )
    .fetch_all(db)
    .await
}

/// Một dòng nhật ký tính cho một việc khi cùng loại việc và một trong hai điều sau đúng:
/// ghi chú có tên việc (nhật ký tự ghi từ việc khoán luôn có), hoặc cả giai đoạn chỉ có một việc
/// loại này. "Việc khác" quá rộng nên luôn phải có tên trong ghi chú.
pub async fn list_progress(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Progress>> {
    sqlx::query_as!(
        Progress,
        r#"SELECT g.hill_id AS "hill_id!", t.id AS task_id,
                  COUNT(DISTINCT l.id) AS "done_count!", MAX(l.done_on) AS last_done_on,
                  EXISTS (
                      SELECT 1
                      FROM work_orders o
                      LEFT JOIN plots op ON op.id = o.plot_id
                      WHERE (op.hill_id = g.hill_id OR o.plot_id IS NULL) AND o.status = 'in_progress'
                        AND lower(o.task_name) = lower(t.name)
                  ) AS "is_assigned!"
           FROM hill_current_stages g
           JOIN guide_tasks t ON t.stage_id = g.stage_id
           LEFT JOIN plots p ON p.hill_id = g.hill_id
           LEFT JOIN farm_logs l
                  ON (l.plot_id = p.id OR (l.plot_id IS NULL AND p.is_active)) AND l.kind = t.kind
                 AND l.done_on >= g.started_on AND l.cancelled_at IS NULL
                 AND (
                     strpos(lower(l.note), lower(t.name)) > 0
                     OR (t.kind <> 'other' AND NOT EXISTS (
                         SELECT 1 FROM guide_tasks other
                         WHERE other.stage_id = t.stage_id AND other.kind = t.kind
                           AND other.id <> t.id
                     ))
                 )
           GROUP BY g.hill_id, t.id"#
    )
    .fetch_all(db)
    .await
}

/// Khóa đồi để hai người đổi giai đoạn cùng lúc thì lần lượt. `None` là không có đồi này.
pub async fn lock_hill(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!("SELECT id FROM hills WHERE id = $1 FOR UPDATE", id)
        .fetch_optional(db)
        .await
}

pub async fn find_stage(
    db: impl PgExecutor<'_>,
    hill_id: Uuid,
) -> sqlx::Result<Option<HillStageInput>> {
    sqlx::query_as!(
        HillStageInput,
        "SELECT stage_id, started_on FROM hill_stages WHERE hill_id = $1",
        hill_id
    )
    .fetch_optional(db)
    .await
}

pub async fn save_stage(
    db: impl PgExecutor<'_>,
    hill_id: Uuid,
    input: &HillStageInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO hill_stages (hill_id, stage_id, started_on)
         VALUES ($1, $2, $3)
         ON CONFLICT (hill_id) DO UPDATE
         SET stage_id = $2, started_on = $3, updated_at = now()",
        hill_id,
        input.stage_id,
        input.started_on
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn lock_task(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Task>> {
    sqlx::query_as!(
        Task,
        r#"SELECT id, stage_id, name, kind AS "kind: FarmLogKind", note
           FROM guide_tasks WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Việc mới đứng cuối giai đoạn.
pub async fn insert_task(db: impl PgExecutor<'_>, input: &TaskInput) -> sqlx::Result<Task> {
    sqlx::query_as!(
        Task,
        r#"INSERT INTO guide_tasks (stage_id, name, kind, note, position)
           VALUES ($1, $2, $3, $4, (
               SELECT COALESCE(MAX(position), 0) + 1 FROM guide_tasks WHERE stage_id = $1
           ))
           RETURNING id, stage_id, name, kind AS "kind: FarmLogKind", note"#,
        input.stage_id,
        input.name,
        input.kind as FarmLogKind,
        input.note
    )
    .fetch_one(db)
    .await
}

pub async fn update_task(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &TaskInput,
) -> sqlx::Result<Task> {
    sqlx::query_as!(
        Task,
        r#"UPDATE guide_tasks
           SET stage_id = $2, name = $3, kind = $4, note = $5, updated_at = now()
           WHERE id = $1
           RETURNING id, stage_id, name, kind AS "kind: FarmLogKind", note"#,
        id,
        input.stage_id,
        input.name,
        input.kind as FarmLogKind,
        input.note
    )
    .fetch_one(db)
    .await
}

pub async fn delete_task(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM guide_tasks WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}
