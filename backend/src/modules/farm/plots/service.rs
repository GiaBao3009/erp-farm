use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{Hill, HillInput, HillWithPlots, Plot, PlotInput, PlotsToday},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::labor::{attendance, staff},
    shared::{
        audit::{self, AuditEntry},
        number::validate_positive,
    },
};

const DUPLICATE_HILL: &str = "Đã có đồi tên này";
const DUPLICATE_PLOT: &str = "Đồi này đã có lô tên này";

pub async fn list(db: &PgPool) -> Result<Vec<HillWithPlots>, AppError> {
    let hills = repo::list_hills(db).await?;
    let mut plots = repo::list_plots(db).await?;
    Ok(hills
        .into_iter()
        .map(|hill| {
            let own = plots.extract_if(.., |plot| plot.hill_id == hill.id);
            HillWithPlots {
                plots: own.collect(),
                hill,
            }
        })
        .collect())
}

pub async fn today(db: &PgPool) -> Result<PlotsToday, AppError> {
    Ok(PlotsToday {
        workers: attendance::service::today(db).await?,
        staff: staff::service::at_plots_today(db).await?,
    })
}

pub async fn create_hill(
    db: &PgPool,
    actor: &CurrentUser,
    input: HillInput,
) -> Result<Hill, AppError> {
    // Bước 1: Validate
    let input = validate_hill(input)?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let hill = repo::insert_hill(&mut *tx, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_HILL))?;
    record(
        &mut tx,
        actor,
        ("create", "hills", hill.id),
        None,
        Some(&hill),
    )
    .await?;
    tx.commit().await?;
    Ok(hill)
}

pub async fn update_hill(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: HillInput,
) -> Result<Hill, AppError> {
    // Bước 1: Validate
    let input = validate_hill(input)?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let before = repo::lock_hill(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let after = repo::update_hill(&mut *tx, id, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_HILL))?;
    record(
        &mut tx,
        actor,
        ("update", "hills", id),
        Some(&before),
        Some(&after),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

pub async fn remove_hill(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::lock_hill(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::delete_hill(&mut *tx, id).await.map_err(|error| {
        AppError::on_foreign_key(
            error,
            AppError::Conflict("Đồi còn lô nên không xóa được".into()),
        )
    })?;
    record(
        &mut tx,
        actor,
        ("delete", "hills", id),
        Some(&before),
        None::<&Hill>,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn create_plot(
    db: &PgPool,
    actor: &CurrentUser,
    input: PlotInput,
) -> Result<Plot, AppError> {
    // Bước 1: Validate
    let input = validate_plot(input)?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let plot = repo::insert_plot(&mut *tx, &input)
        .await
        .map_err(plot_write_error)?;
    record(
        &mut tx,
        actor,
        ("create", "plots", plot.id),
        None,
        Some(&plot),
    )
    .await?;
    tx.commit().await?;
    Ok(plot)
}

pub async fn update_plot(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PlotInput,
) -> Result<Plot, AppError> {
    // Bước 1: Validate
    let input = validate_plot(input)?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let before = repo::lock_plot(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let after = repo::update_plot(&mut *tx, id, &input)
        .await
        .map_err(plot_write_error)?;
    record(
        &mut tx,
        actor,
        ("update", "plots", id),
        Some(&before),
        Some(&after),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

/// Lô đã có dữ liệu thì không xóa được, chỉ ẩn. Khóa ngoại ở DB là nơi chặn.
pub async fn remove_plot(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::lock_plot(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::delete_plot(&mut *tx, id).await.map_err(|error| {
        AppError::on_foreign_key(
            error,
            AppError::Conflict(
                "Lô đã có dữ liệu nên không xóa được. Bỏ tick \"Đang dùng\" để ẩn lô".into(),
            ),
        )
    })?;
    record(
        &mut tx,
        actor,
        ("delete", "plots", id),
        Some(&before),
        None::<&Plot>,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

fn validate_hill(input: HillInput) -> Result<HillInput, AppError> {
    Ok(HillInput {
        name: validate_name(&input.name)?,
        area_ha: validate_area(input.area_ha)?,
    })
}

fn validate_plot(input: PlotInput) -> Result<PlotInput, AppError> {
    if input.tree_count.is_some_and(|count| count < 0) {
        return Err(AppError::validation("Số cây không được âm"));
    }
    if input
        .planting_year
        .is_some_and(|year| !(1900..=2200).contains(&year))
    {
        return Err(AppError::validation("Năm trồng không hợp lệ"));
    }
    Ok(PlotInput {
        name: validate_name(&input.name)?,
        area_ha: validate_area(input.area_ha)?,
        ..input
    })
}

fn validate_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    match name.chars().count() {
        1..=100 => Ok(name.into()),
        _ => Err(AppError::validation("Tên phải từ 1 đến 100 ký tự")),
    }
}

fn validate_area(area: Option<Decimal>) -> Result<Option<Decimal>, AppError> {
    area.map(|value| validate_positive(value, 3, "Diện tích"))
        .transpose()
}

fn plot_write_error(error: sqlx::Error) -> AppError {
    match AppError::on_unique(error, DUPLICATE_PLOT) {
        AppError::Database(error) => {
            AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
        }
        other => other,
    }
}

async fn record<T: Serialize>(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    (action, entity, entity_id): (&str, &str, Uuid),
    before: Option<&T>,
    after: Option<&T>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity,
        entity_id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}
