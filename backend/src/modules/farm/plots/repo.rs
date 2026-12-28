use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Hill, HillInput, Plot};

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
        "SELECT id, hill_id, name, area_ha, tree_count, planting_year, is_active
         FROM plots
         ORDER BY is_active DESC, name, id
         LIMIT 2000"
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
        "SELECT id, hill_id, name, area_ha, tree_count, planting_year, is_active
         FROM plots
         WHERE hill_id = $1
         ORDER BY is_active DESC, name, id",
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
        "INSERT INTO plots (hill_id, name, tree_count, planting_year, is_active)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, hill_id, name, area_ha, tree_count, planting_year, is_active",
        hill_id,
        PLOT_NAME,
        input.tree_count,
        input.planting_year,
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
        "UPDATE plots
         SET tree_count = $2, planting_year = $3, is_active = $4, updated_at = now()
         WHERE hill_id = $1
         RETURNING id, hill_id, name, area_ha, tree_count, planting_year, is_active",
        hill_id,
        input.tree_count,
        input.planting_year,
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
