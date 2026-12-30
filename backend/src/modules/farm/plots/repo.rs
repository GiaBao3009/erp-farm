use chrono::NaiveDate;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    Hill, HillInput, HillTrees, LastLog, Plot, TreeAge, TreeChange, TreeChangeInput, TreeChangeKind,
};
use crate::{modules::farm::farm_logs::model::FarmLogKind, shared::photo::Photo};

/// Tên lô ngầm của mỗi đồi, không hiện trên màn hình.
const PLOT_NAME: &str = "Lô 1";

pub async fn list_hills(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Hill>> {
    sqlx::query_as!(
        Hill,
        "SELECT id, name, area_ha FROM hills ORDER BY name, id LIMIT 500"
    )
    .fetch_all(db)
    .await
}

pub async fn list_plots(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Plot>> {
    sqlx::query_as!(
        Plot,
        r#"SELECT id, hill_id, name, area_ha, tree_count, planting_year, planting_month,
                  tree_age_months(planting_year, planting_month) AS "age: TreeAge", is_active
           FROM plots
           ORDER BY is_active DESC, name, id
           LIMIT 2000"#
    )
    .fetch_all(db)
    .await
}

pub async fn lock_hill(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Hill>> {
    sqlx::query_as!(
        Hill,
        "SELECT id, name, area_ha FROM hills WHERE id = $1 FOR UPDATE",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn list_hill_plots(db: impl PgExecutor<'_>, hill_id: Uuid) -> sqlx::Result<Vec<Plot>> {
    sqlx::query_as!(
        Plot,
        r#"SELECT id, hill_id, name, area_ha, tree_count, planting_year, planting_month,
                  tree_age_months(planting_year, planting_month) AS "age: TreeAge", is_active
           FROM plots
           WHERE hill_id = $1
           ORDER BY is_active DESC, name, id"#,
        hill_id
    )
    .fetch_all(db)
    .await
}

pub async fn insert_hill(db: impl PgExecutor<'_>, input: &HillInput) -> sqlx::Result<Hill> {
    sqlx::query_as!(
        Hill,
        "INSERT INTO hills (name, area_ha) VALUES ($1, $2) RETURNING id, name, area_ha",
        input.name,
        input.area_ha
    )
    .fetch_one(db)
    .await
}

pub async fn update_hill(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &HillInput,
) -> sqlx::Result<Hill> {
    sqlx::query_as!(
        Hill,
        "UPDATE hills SET name = $2, area_ha = $3, updated_at = now()
         WHERE id = $1
         RETURNING id, name, area_ha",
        id,
        input.name,
        input.area_ha
    )
    .fetch_one(db)
    .await
}

pub async fn delete_hill(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM hills WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn insert_plot(
    db: impl PgExecutor<'_>,
    hill_id: Uuid,
    input: &HillInput,
) -> sqlx::Result<Plot> {
    sqlx::query_as!(
        Plot,
        r#"INSERT INTO plots
               (hill_id, name, tree_count, planting_year, planting_month, is_active)
           VALUES ($1, $2, $3, $4, $5, $6)
           RETURNING id, hill_id, name, area_ha, tree_count, planting_year, planting_month,
                     tree_age_months(planting_year, planting_month) AS "age: TreeAge", is_active"#,
        hill_id,
        PLOT_NAME,
        input.tree_count,
        input.planting_year,
        input.planting_month,
        input.is_active
    )
    .fetch_one(db)
    .await
}

pub async fn update_plots(
    db: impl PgExecutor<'_>,
    hill_id: Uuid,
    input: &HillInput,
) -> sqlx::Result<Vec<Plot>> {
    sqlx::query_as!(
        Plot,
        r#"UPDATE plots
           SET tree_count = $2, planting_year = $3, planting_month = $4, is_active = $5,
               updated_at = now()
           WHERE hill_id = $1
           RETURNING id, hill_id, name, area_ha, tree_count, planting_year, planting_month,
                     tree_age_months(planting_year, planting_month) AS "age: TreeAge", is_active"#,
        hill_id,
        input.tree_count,
        input.planting_year,
        input.planting_month,
        input.is_active
    )
    .fetch_all(db)
    .await
}

pub async fn delete_plots(db: impl PgExecutor<'_>, hill_id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM plots WHERE hill_id = $1", hill_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Ngày hôm nay theo giờ Việt Nam.
pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

pub struct TreeSummary {
    pub hill_name: String,
    pub tree_count: Option<i32>,
    pub dead_total: i64,
    pub replanted_total: i64,
    pub missing_total: i64,
}

pub async fn find_tree_summary(
    db: impl PgExecutor<'_>,
    plot_id: Uuid,
) -> sqlx::Result<Option<TreeSummary>> {
    sqlx::query_as!(
        TreeSummary,
        r#"SELECT h.name AS hill_name, p.tree_count,
                  COALESCE(SUM(c.quantity) FILTER (WHERE c.kind = 'dead'), 0) AS "dead_total!",
                  COALESCE(SUM(c.quantity) FILTER (WHERE c.kind = 'replanted'), 0)
                      AS "replanted_total!",
                  COALESCE(SUM(m.missing), 0) AS "missing_total!"
           FROM plots p
           JOIN hills h ON h.id = p.hill_id
           LEFT JOIN tree_changes c ON c.plot_id = p.id
           LEFT JOIN tree_missing m ON m.id = c.id
           WHERE p.id = $1
           GROUP BY h.name, p.tree_count"#,
        plot_id
    )
    .fetch_optional(db)
    .await
}

pub struct HillMissing {
    pub hill_id: Uuid,
    pub missing: i64,
}

/// Số cây chưa dặm của những đồi còn thiếu cây.
pub async fn list_hill_missing(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<HillMissing>> {
    sqlx::query_as!(
        HillMissing,
        r#"SELECT p.hill_id, SUM(m.missing) AS "missing!"
           FROM tree_missing m
           JOIN plots p ON p.id = m.plot_id
           WHERE m.missing > 0
           GROUP BY p.hill_id"#
    )
    .fetch_all(db)
    .await
}

/// Dòng nhật ký mới nhất của từng đồi. Việc ghi cho tất cả các đồi tính cho mọi đồi đang canh tác.
pub async fn list_last_logs(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<LastLog>> {
    sqlx::query_as!(
        LastLog,
        r#"SELECT DISTINCT ON (p.hill_id)
                  p.hill_id, l.kind AS "kind: FarmLogKind", l.note, l.done_on
           FROM plots p
           JOIN farm_logs l ON l.plot_id = p.id OR (l.plot_id IS NULL AND p.is_active)
           WHERE l.cancelled_at IS NULL
           ORDER BY p.hill_id, l.done_on DESC, l.id DESC"#
    )
    .fetch_all(db)
    .await
}

/// `only_missing`: chỉ những chỗ cây chết chưa dặm đủ.
pub async fn list_tree_changes(
    db: impl PgExecutor<'_>,
    plot_id: Uuid,
    only_missing: bool,
) -> sqlx::Result<Vec<TreeChange>> {
    sqlx::query_as!(
        TreeChange,
        r#"SELECT c.id, c.plot_id, c.kind AS "kind: TreeChangeKind", c.quantity, c.changed_on,
                  c.note, c.place, c.photo IS NOT NULL AS "has_photo!", c.dead_change_id,
                  m.missing AS "missing!", u.full_name AS created_by_name
           FROM tree_changes c
           JOIN users u ON u.id = c.created_by
           JOIN tree_missing m ON m.id = c.id
           WHERE c.plot_id = $1 AND (NOT $2 OR m.missing > 0)
           ORDER BY c.changed_on DESC, c.id DESC
           LIMIT 200"#,
        plot_id,
        only_missing
    )
    .fetch_all(db)
    .await
}

pub async fn find_tree_change(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<TreeChange>> {
    sqlx::query_as!(
        TreeChange,
        r#"SELECT c.id, c.plot_id, c.kind AS "kind: TreeChangeKind", c.quantity, c.changed_on,
                  c.note, c.place, c.photo IS NOT NULL AS "has_photo!", c.dead_change_id,
                  m.missing AS "missing!", u.full_name AS created_by_name
           FROM tree_changes c
           JOIN users u ON u.id = c.created_by
           JOIN tree_missing m ON m.id = c.id
           WHERE c.id = $1"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn find_tree_photo(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Vec<u8>>> {
    let photo = sqlx::query_scalar!("SELECT photo FROM tree_changes WHERE id = $1", id)
        .fetch_optional(db)
        .await?;
    Ok(photo.flatten())
}

/// `None` là không có đồi này, `Some(None)` là đồi chưa ghi số cây.
pub async fn lock_tree_count(
    db: impl PgExecutor<'_>,
    plot_id: Uuid,
) -> sqlx::Result<Option<Option<i32>>> {
    sqlx::query_scalar!(
        "SELECT tree_count FROM plots WHERE id = $1 FOR UPDATE",
        plot_id
    )
    .fetch_optional(db)
    .await
}

pub async fn set_tree_count(
    db: impl PgExecutor<'_>,
    plot_id: Uuid,
    tree_count: i32,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE plots SET tree_count = $2, updated_at = now() WHERE id = $1",
        plot_id,
        tree_count
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert_tree_change(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &TreeChangeInput,
    note: &str,
    place: &str,
    photo: Option<&Photo>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO tree_changes
             (request_id, plot_id, kind, quantity, changed_on, note, place, photo, thumbnail,
              dead_change_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.plot_id,
        input.kind as TreeChangeKind,
        input.quantity,
        input.changed_on,
        note,
        place,
        photo.map(|photo| photo.photo.as_slice()),
        photo.map(|photo| photo.thumbnail.as_slice()),
        input.dead_change_id,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// `false` là dòng đã bị xóa trước đó.
pub async fn delete_tree_change(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    let result = sqlx::query!("DELETE FROM tree_changes WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_hill_trees(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<HillTrees>> {
    sqlx::query_as!(
        HillTrees,
        r#"SELECT h.name AS hill_name, p.tree_count AS alive,
                  COALESCE(SUM(c.quantity) FILTER (WHERE c.kind = 'dead'), 0) AS "dead!",
                  COALESCE(SUM(m.missing), 0) AS "missing!"
           FROM plots p
           JOIN hills h ON h.id = p.hill_id
           LEFT JOIN tree_changes c ON c.plot_id = p.id
           LEFT JOIN tree_missing m ON m.id = c.id
           WHERE p.is_active
           GROUP BY p.id, h.name, p.tree_count"#
    )
    .fetch_all(db)
    .await
}
