use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        DayInput, DayStatus, PlotOption, StaffDay, StaffInput, StaffMonth, StaffRow, StaffToday,
        WorkInput,
    },
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::labor::salaries,
    shared::{
        audit::{self, AuditEntry},
        month::month_bounds,
        text::validate_text,
    },
};

const ENTITY: &str = "staff";
const DUPLICATE_NAME: &str = "Đã có nhân sự tên này";

/// Cho module salaries: ngày công của từng người trong tháng.
pub async fn month_rows(db: &PgPool, month: NaiveDate) -> Result<Vec<StaffRow>, AppError> {
    let (start, next) = month_bounds(month)?;
    Ok(repo::list(db, start, next).await?)
}

/// Cho module salaries: khóa một người rồi mới trả lương. Không có người này thì báo lỗi.
pub async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<StaffInput, AppError> {
    repo::lock(connection, id).await?.ok_or(AppError::NotFound)
}

/// Cho module salaries: ngày công của một người, đọc trong transaction trả lương.
pub async fn worked_days(
    connection: &mut PgConnection,
    id: Uuid,
    month: NaiveDate,
) -> Result<Decimal, AppError> {
    let (start, next) = month_bounds(month)?;
    let rows = repo::list(connection, start, next).await?;
    let row = rows.into_iter().find(|row| row.id == id);
    Ok(row.ok_or(AppError::NotFound)?.worked_days)
}

pub async fn today(db: &PgPool) -> Result<NaiveDate, AppError> {
    Ok(repo::today(db).await?)
}

pub async fn list(db: &PgPool, month: NaiveDate) -> Result<Vec<StaffMonth>, AppError> {
    let (start, next) = month_bounds(month)?;
    let rows = repo::list(db, start, next).await?;
    let days = repo::list_days(db, start, next).await?;
    let works = repo::list_works(db, start, next).await?;
    Ok(rows
        .into_iter()
        .map(|row| StaffMonth {
            days: days
                .iter()
                .filter(|day| day.staff_id == row.id)
                .map(|day| StaffDay {
                    date: day.work_date,
                    status: day.status,
                    works: works
                        .iter()
                        .filter(|work| work.staff_id == row.id && work.work_date == day.work_date)
                        .cloned()
                        .collect(),
                })
                .collect(),
            id: row.id,
            name: row.name,
            position: row.position,
            is_active: row.is_active,
            worked_days: row.worked_days,
            off_days: row.off_days,
            is_locked: row.is_locked,
        })
        .collect())
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: StaffInput) -> Result<(), AppError> {
    let input = validate(input)?;
    let mut tx = db.begin().await?;
    let id = repo::insert(&mut *tx, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
    record(&mut tx, actor, "create", id, None::<&StaffInput>, &input).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: StaffInput,
) -> Result<(), AppError> {
    let input = validate(input)?;
    let mut tx = db.begin().await?;
    let before = lock(&mut tx, id).await?;
    repo::update(&mut *tx, id, &input)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
    record(&mut tx, actor, "update", id, Some(&before), &input).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn mark_day(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: DayInput,
) -> Result<(), AppError> {
    // Bước 1: Không chấm trước cho ngày chưa tới
    if input.date > repo::today(db).await? {
        return Err(AppError::validation("Chưa tới ngày này nên chưa chấm được"));
    }

    // Bước 2: Tháng đã trả lương thì khóa, nếu không ngày công sẽ khác số tiền đã trả
    let mut tx = db.begin().await?;
    lock(&mut tx, id).await?;
    if salaries::service::is_paid(&mut tx, id, input.date).await? {
        return Err(AppError::Conflict(
            "Tháng này đã trả lương nên không sửa ngày công được nữa".into(),
        ));
    }

    // Bước 3: Lưu và ghi nhật ký
    let before = DayInput {
        date: input.date,
        status: repo::find_day(&mut *tx, id, input.date).await?,
    };
    repo::save_day(&mut *tx, id, actor.id, input).await?;
    if input.status == Some(DayStatus::Off) {
        repo::delete_works_of_day(&mut *tx, id, input.date).await?;
    }
    record(&mut tx, actor, "mark_day", id, Some(&before), &input).await?;
    tx.commit().await?;
    Ok(())
}

/// Ghi thêm trong ngày ở lô nào, làm gì. Không đổi ngày công nên tháng đã trả lương vẫn ghi được.
pub async fn add_work(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: WorkInput,
) -> Result<(), AppError> {
    let note = input.note.trim();
    if note.chars().count() > 200 {
        return Err(AppError::validation("Ghi chú tối đa 200 ký tự"));
    }
    let input = WorkInput {
        note: note.into(),
        ..input
    };
    let mut tx = db.begin().await?;
    let saved = repo::save_work(&mut *tx, id, actor.id, &input)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
        })?;
    let Some(work_id) = saved else {
        return Err(AppError::validation(
            "Chấm Cả ngày hoặc Nửa ngày trước rồi mới ghi được đồi và việc",
        ));
    };
    record_work(&mut tx, actor, "save", work_id, None, Some(&input)).await?;
    tx.commit().await?;
    Ok(())
}

/// Bấm xóa hai lần thì lần sau không làm gì.
pub async fn remove_work(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    work_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    if let Some(before) = repo::delete_work(&mut *tx, id, work_id).await? {
        record_work(&mut tx, actor, "delete", work_id, Some(&before), None).await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn record_work(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    before: Option<&WorkInput>,
    after: Option<&WorkInput>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "staff_day_works",
        entity_id: id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

pub async fn list_plots(db: &PgPool) -> Result<Vec<PlotOption>, AppError> {
    Ok(repo::list_plots(db).await?)
}

/// Hôm nay nhân sự ở lô nào, cho màn hình Đồi canh tác.
pub async fn at_plots_today(db: &PgPool) -> Result<Vec<StaffToday>, AppError> {
    Ok(repo::list_today(db).await?)
}

fn validate(input: StaffInput) -> Result<StaffInput, AppError> {
    Ok(StaffInput {
        name: validate_text(&input.name, 100, "Tên")?,
        position: validate_text(&input.position, 100, "Công việc")?,
        is_active: input.is_active,
    })
}

async fn record<T: Serialize>(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    before: Option<&T>,
    after: &T,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: ENTITY,
        entity_id: id,
        before: match before {
            Some(data) => audit::snapshot(data)?,
            None => None,
        },
        after: audit::snapshot(after)?,
    };
    audit::record(connection, entry).await?;
    Ok(())
}
