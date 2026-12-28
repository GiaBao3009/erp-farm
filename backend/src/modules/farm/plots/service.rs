use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{HillInput, HillWithPlots, PlotsToday},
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
) -> Result<HillWithPlots, AppError> {
    // Bước 1: Validate
    let input = validate_hill(input)?;

    // Bước 2: Lưu đồi kèm lô ngầm, và ghi lịch sử
    let mut tx = db.begin().await?;
    let hill = repo::insert_hill(&mut *tx, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_HILL))?;
    let plot = repo::insert_plot(&mut *tx, hill.id, &input).await?;
    let created = HillWithPlots {
        hill,
        plots: vec![plot],
    };
    record(&mut tx, actor, "create", None, Some(&created)).await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn update_hill(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: HillInput,
) -> Result<HillWithPlots, AppError> {
    // Bước 1: Validate
    let input = validate_hill(input)?;

    // Bước 2: Lưu và ghi lịch sử
    let mut tx = db.begin().await?;
    let before = lock_hill(&mut tx, id).await?;
    let hill = repo::update_hill(&mut *tx, id, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_HILL))?;
    let plots = repo::update_plots(&mut *tx, id, &input).await?;
    let after = HillWithPlots { hill, plots };
    record(&mut tx, actor, "update", Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}

/// Đồi đã có dữ liệu thì không xóa được, chỉ bỏ "Đang canh tác". Khóa ngoại ở DB là nơi chặn.
pub async fn remove_hill(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = lock_hill(&mut tx, id).await?;
    repo::delete_plots(&mut *tx, id).await.map_err(|error| {
        AppError::on_foreign_key(
            error,
            AppError::Conflict(
                "Đồi đã có dữ liệu nên không xóa được. Bỏ tick \"Đang canh tác\" để ẩn khi giao việc"
                    .into(),
            ),
        )
    })?;
    repo::delete_hill(&mut *tx, id).await?;
    record(&mut tx, actor, "delete", Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

async fn lock_hill(connection: &mut PgConnection, id: Uuid) -> Result<HillWithPlots, AppError> {
    let hill = repo::lock_hill(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let plots = repo::list_hill_plots(connection, id).await?;
    Ok(HillWithPlots { hill, plots })
}

fn validate_hill(input: HillInput) -> Result<HillInput, AppError> {
    if input.tree_count.is_some_and(|count| count < 0) {
        return Err(AppError::validation("Số cây không được âm"));
    }
    if input
        .planting_year
        .is_some_and(|year| !(1900..=2200).contains(&year))
    {
        return Err(AppError::validation("Năm trồng không hợp lệ"));
    }
    Ok(HillInput {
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

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&HillWithPlots>,
    after: Option<&HillWithPlots>,
) -> Result<(), AppError> {
    let Some(saved) = after.or(before) else {
        return Ok(());
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "hills",
        entity_id: saved.hill.id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}
