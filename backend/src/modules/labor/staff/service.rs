use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        DayInput, DayStatus, LeftInput, PlotOption, Staff, StaffDay, StaffInput, StaffMonth,
        StaffRow, StaffToday, WorkInput,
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
pub async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<Staff, AppError> {
    repo::lock(connection, id).await?.ok_or(AppError::NotFound)
}

/// Cho module salaries: một người trong tháng, đọc trong transaction trả lương.
pub async fn month_row(
    connection: &mut PgConnection,
    id: Uuid,
    month: NaiveDate,
) -> Result<StaffRow, AppError> {
    let (start, next) = month_bounds(month)?;
    let rows = repo::list(connection, start, next).await?;
    let row = rows.into_iter().find(|row| row.id == id);
    row.ok_or(AppError::NotFound)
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
            started_on: row.started_on,
            ended_on: row.ended_on,
            worked_days: row.worked_days,
            off_days: row.off_days,
            is_locked: row.is_locked,
        })
        .collect())
}

pub async fn create(db: &PgPool, actor: &CurrentUser, input: StaffInput) -> Result<(), AppError> {
    // Bước 1: Validate. Người chấm công không được ghi lương
    let rate = input.rate;
    if rate.is_some() && !salaries::service::can_set_rate(actor) {
        return Err(AppError::Forbidden("Bạn không có quyền ghi mức lương"));
    }
    let staff = validate(input, None)?;

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let id = repo::insert(&mut *tx, &staff)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
    record(&mut tx, actor, "create", id, None::<&Staff>, &staff).await?;
    if let Some(rate) = rate {
        salaries::service::save_rate(&mut tx, actor, id, rate).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Sửa tên, công việc, ngày vào làm.
pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: StaffInput,
) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = lock(&mut tx, id).await?;
    let after = validate(input, Some(&before))?;
    save(&mut tx, actor, id, &before, &after).await?;
    tx.commit().await?;
    Ok(())
}

/// Nghỉ hẳn từ hôm nay, hoặc làm lại. Không xóa ai để giữ sổ lương.
pub async fn set_left(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: LeftInput,
) -> Result<(), AppError> {
    // Bước 1: Đúng tình trạng rồi thì thôi, bấm hai lần không đổi ngày nghỉ
    let today = repo::today(db).await?;
    let mut tx = db.begin().await?;
    let before = lock(&mut tx, id).await?;
    if before.is_active != input.is_left {
        return Ok(());
    }

    // Bước 2: Làm lại ngay trong tháng thì coi như chưa nghỉ. Qua tháng khác thì vào làm từ hôm
    // nay, nên lương cũ phải trả xong trước, nếu không tháng cũ sẽ tính sai số ngày
    let mut after = before.clone();
    after.is_active = !input.is_left;
    if input.is_left {
        after.ended_on = Some(before.started_on.map_or(today, |day| day.max(today)));
    } else {
        let is_same_month = before
            .ended_on
            .is_some_and(|day| (day.year(), day.month()) == (today.year(), today.month()));
        if !is_same_month {
            if repo::has_unpaid_month(&mut *tx, id).await? {
                return Err(AppError::Conflict(
                    "Người này còn tháng chưa trả lương. Trả xong rồi mới cho làm lại được".into(),
                ));
            }
            after.started_on = Some(today);
        }
        after.ended_on = None;
    }

    // Bước 3: Lưu và ghi nhật ký
    save(&mut tx, actor, id, &before, &after).await?;
    tx.commit().await?;
    Ok(())
}

async fn save(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
    before: &Staff,
    after: &Staff,
) -> Result<(), AppError> {
    repo::update(&mut *connection, id, after)
        .await
        .map_err(|error| AppError::on_unique(error, DUPLICATE_NAME))?;
    record(connection, actor, "update", id, Some(before), after).await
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
    let staff = lock(&mut tx, id).await?;
    if staff.started_on.is_some_and(|day| input.date < day) {
        return Err(AppError::validation("Ngày này người đó chưa vào làm"));
    }
    if staff.ended_on.is_some_and(|day| input.date > day) {
        return Err(AppError::validation("Ngày này người đó đã nghỉ hẳn"));
    }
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

fn validate(input: StaffInput, before: Option<&Staff>) -> Result<Staff, AppError> {
    let ended_on = before.and_then(|staff| staff.ended_on);
    if input
        .started_on
        .zip(ended_on)
        .is_some_and(|(start, end)| start > end)
    {
        return Err(AppError::validation(
            "Ngày vào làm phải trước ngày nghỉ hẳn",
        ));
    }
    Ok(Staff {
        name: validate_text(&input.name, 100, "Tên")?,
        position: validate_text(&input.position, 100, "Công việc")?,
        is_active: before.is_none_or(|staff| staff.is_active),
        started_on: input.started_on,
        ended_on,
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
