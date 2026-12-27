use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{Hill, HillInput, Plot, PlotInput};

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

pub async fn lock_plot(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Plot>> {
    sqlx::query_as!(
        Plot,
        "SELECT id, hill_id, name, area_ha, tree_count, planting_year, is_active
         FROM plots
         WHERE id = $1
         FOR UPDATE",
        id
    )
    .fetch_optional(db)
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

pub async fn insert_plot(db: impl PgExecutor<'_>, input: &PlotInput) -> sqlx::Result<Plot> {
    sqlx::query_as!(
        Plot,
        "INSERT INTO plots (hill_id, name, area_ha, tree_count, planting_year, is_active)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, hill_id, name, area_ha, tree_count, planting_year, is_active",
        input.hill_id,
        input.name,
        input.area_ha,
        input.tree_count,
        input.planting_year,
        input.is_active
    )
    .fetch_one(db)
    .await
}

pub async fn update_plot(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &PlotInput,
) -> sqlx::Result<Plot> {
    sqlx::query_as!(
        Plot,
        "UPDATE plots
         SET hill_id = $2, name = $3, area_ha = $4, tree_count = $5, planting_year = $6,
             is_active = $7, updated_at = now()
         WHERE id = $1
         RETURNING id, hill_id, name, area_ha, tree_count, planting_year, is_active",
        id,
        input.hill_id,
        input.name,
        input.area_ha,
        input.tree_count,
        input.planting_year,
        input.is_active
    )
    .fetch_one(db)
    .await
}

pub async fn delete_plot(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM plots WHERE id = $1", id)
        .execute(db)
        .await?;
    Ok(())
}
