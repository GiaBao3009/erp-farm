use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use serde::Serialize;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        AssignmentDetail, Attendance, AttendanceOptions, CheckInInput, CheckOutInput, CreateInput,
        DayItem, DoneInput, NewWorker, TimeInput, Worker, WorkerInput,
    },
    repo::{self, NewAttendance},
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::{
        farm::farm_logs,
        labor::work_orders::{
            self,
            model::{FinishQuestion, StatusInput, TaskInput, WorkOrderStatus},
        },
        warehouse::stock,
    },
    shared::{
        audit::{self, AuditEntry},
        money_source::PaidFrom,
    },
};

/// Giờ Việt Nam đi trước UTC 7 tiếng, không có giờ mùa hè
const VN_OFFSET: TimeDelta = TimeDelta::hours(7);
/// Đồng hồ điện thoại được chạy nhanh hơn máy chủ tối đa chừng này
const CLOCK_TOLERANCE: TimeDelta = TimeDelta::minutes(5);
const MAX_SHIFT: TimeDelta = TimeDelta::hours(24);
const MAX_PEOPLE: usize = 200;
const RECENT_TASKS: i64 = 8;
const ENTRIES: &str = "attendances";

/// Danh sách của một ngày: ai làm việc gì, ở đâu, đã vào làm chưa. `date` trống là mọi việc chưa
/// xong và việc xong hôm nay.
pub async fn day(db: &PgPool, date: Option<NaiveDate>) -> Result<Vec<DayItem>, AppError> {
    let assignments = repo::list_assignments(db, date).await?;
    let entries_on = date.unwrap_or_else(|| vn_date(Utc::now()));
    let mut entries = repo::list_entries(db, entries_on).await?;
    let ids: Vec<Uuid> = assignments.iter().map(|assignment| assignment.id).collect();
    let mut supplies = work_orders::service::list_planned(db, &ids).await?;
    Ok(assignments
        .into_iter()
        .map(|assignment| {
            let own = |entry: &mut Attendance| entry.work_order_id == assignment.id;
            DayItem {
                entries: entries.extract_if(.., own).collect(),
                supplies: supplies
                    .extract_if(.., |supply| supply.work_order_id == assignment.id)
                    .collect(),
                assignment,
            }
        })
        .collect())
}

/// Danh sách của hôm nay, cho màn hình Đồi canh tác.
pub async fn today(db: &PgPool) -> Result<Vec<DayItem>, AppError> {
    day(db, Some(vn_date(Utc::now()))).await
}

pub async fn options(db: &PgPool) -> Result<AttendanceOptions, AppError> {
    Ok(AttendanceOptions {
        workers: repo::list_worker_options(db).await?,
        plots: repo::list_plot_options(db).await?,
        tasks: repo::list_recent_tasks(db, RECENT_TASKS).await?,
        supplies: stock::service::list_active(db).await?,
        last_sprays: farm_logs::service::last_sprays(db).await?,
    })
}

pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<AssignmentDetail, AppError> {
    Ok(AssignmentDetail {
        assignment: repo::find_assignment(db, id)
            .await?
            .ok_or(AppError::NotFound)?,
        supplies: work_orders::service::list_planned(db, &[id]).await?,
        coworkers: repo::list_coworkers(db, id).await?,
    })
}

/// Ảnh kèm theo việc.
pub async fn photo(db: &PgPool, id: Uuid, is_small: bool) -> Result<Vec<u8>, AppError> {
    work_orders::service::photo(db, id, is_small).await
}

/// Thêm nhiều người cùng một việc: mỗi người thành một việc khoán riêng, tiền riêng.
pub async fn create(db: &PgPool, actor: &CurrentUser, input: CreateInput) -> Result<(), AppError> {
    // Bước 1: Validate
    if input.workers.is_empty() || input.workers.len() > MAX_PEOPLE {
        return Err(AppError::validation("Mỗi lần thêm từ 1 đến 200 người"));
    }
    let task = work_orders::service::validate_task(input.task)?;

    // Bước 2: Lấy thợ (tên mới thì tạo) và ghi việc cho từng người, lỗi một người thì bỏ cả lần này
    let mut tx = db.begin().await?;
    let mut added = HashSet::new();
    let mut ids = Vec::with_capacity(input.workers.len());
    for new_worker in &input.workers {
        let worker = resolve_worker(&mut tx, actor, new_worker).await?;
        if !added.insert(worker.id) {
            return Err(AppError::validation(format!(
                "{} bị nhập hai lần",
                worker.name
            )));
        }
        let request_id = new_worker.request_id;
        let order =
            work_orders::service::create(&mut tx, actor, request_id, worker.id, &task).await?;
        if let Some(amount) = new_worker.amount {
            work_orders::service::set_first_amount(&mut tx, actor, &order, amount).await?;
        }
        if order.status == WorkOrderStatus::InProgress {
            ids.push(order.id);
        }
    }

    // Bước 3: Vật tư dự kiến và ảnh dùng chung cho cả nhóm
    let planned = task.supplies.as_deref();
    work_orders::service::set_attachments(&mut tx, actor, &ids, planned, &task.photo).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn update(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: TaskInput,
) -> Result<(), AppError> {
    work_orders::service::update_task(db, actor, id, input).await
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    work_orders::service::remove(db, actor, id).await
}

pub async fn finish_question(db: &PgPool, id: Uuid) -> Result<FinishQuestion, AppError> {
    work_orders::service::finish_question(db, id).await
}

/// Tổ trưởng chỉ báo xong hoặc chưa xong. Thanh toán nằm ở màn hình tiền khoán.
pub async fn set_done(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: DoneInput,
) -> Result<(), AppError> {
    let status = if input.is_done {
        WorkOrderStatus::Done
    } else {
        WorkOrderStatus::InProgress
    };
    let input = StatusInput {
        status,
        deduction: None,
        deduction_reason: String::new(),
        paid_from: PaidFrom::default(),
        payer: String::new(),
        supplies_used: input.supplies_used,
    };
    work_orders::service::change_status(db, actor, id, input).await?;
    Ok(())
}

/// Điểm danh vào làm. Gửi lại cùng `id` (mất sóng, bấm hai lần) thì trả về dòng đã ghi.
pub async fn check_in(
    db: &PgPool,
    actor: &CurrentUser,
    input: CheckInInput,
) -> Result<Attendance, AppError> {
    // Bước 1: Kiểm tra giờ
    validate_times(input.check_in_at, input.check_out_at)?;

    // Bước 2: Đã ghi ở lần gửi trước thì trả lại dòng đó
    let mut tx = db.begin().await?;
    if let Some(entry) = repo::find_entry(&mut *tx, input.id).await? {
        return own_entry(actor, entry);
    }

    // Bước 3: Lưu. Hai lần gửi trùng tới cùng lúc thì lần sau nhận dòng của lần trước
    let entry = NewAttendance {
        id: input.id,
        work_order_id: input.work_order_id,
        work_date: vn_date(input.check_in_at),
        check_in_at: input.check_in_at,
        check_out_at: input.check_out_at,
        time_edited_by: input.is_manual.then_some(actor.id),
        created_by: actor.id,
    };
    let inserted = repo::insert_entry(&mut *tx, &entry)
        .await
        .map_err(entry_error)?;
    let entry = load_entry(&mut tx, input.id).await?;
    if !inserted {
        return own_entry(actor, entry);
    }

    // Bước 4: Ghi nhật ký
    record(&mut tx, actor, ENTRIES, entry.id, None, Some(&entry)).await?;
    tx.commit().await?;
    Ok(entry)
}

/// Ghi giờ về cho một hoặc nhiều người. Ai đã về rồi thì giữ nguyên giờ cũ.
pub async fn check_out(
    db: &PgPool,
    actor: &CurrentUser,
    input: CheckOutInput,
) -> Result<Vec<Attendance>, AppError> {
    // Bước 1: Kiểm tra đầu vào
    if input.ids.is_empty() || input.ids.len() > MAX_PEOPLE {
        return Err(AppError::validation("Mỗi lần cho về từ 1 đến 200 người"));
    }

    // Bước 2: Khóa các dòng, ghi giờ về cho người còn đang làm
    let mut tx = db.begin().await?;
    let entries = repo::lock_entries(&mut *tx, &input.ids).await?;
    let mut result = Vec::with_capacity(entries.len());
    for before in entries {
        if before.check_out_at.is_some() {
            result.push(before);
            continue;
        }
        validate_times(before.check_in_at, Some(input.check_out_at))?;
        repo::set_check_out(&mut *tx, before.id, input.check_out_at).await?;

        // Bước 3: Ghi nhật ký từng người
        let after = load_entry(&mut tx, before.id).await?;
        let change = (Some(&before), Some(&after));
        record(&mut tx, actor, ENTRIES, after.id, change.0, change.1).await?;
        result.push(after);
    }
    tx.commit().await?;
    Ok(result)
}

/// Sửa giờ bằng tay. Giờ cũ được giữ trong nhật ký.
pub async fn update_entry(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: TimeInput,
) -> Result<Attendance, AppError> {
    // Bước 1: Kiểm tra giờ, không cho dời sang ngày khác
    validate_times(input.check_in_at, input.check_out_at)?;
    let mut tx = db.begin().await?;
    let before = lock_entry(&mut tx, id).await?;
    if vn_date(input.check_in_at) != before.work_date {
        return Err(AppError::validation("Giờ vào phải nằm trong ngày đang sửa"));
    }

    // Bước 2: Lưu và ghi nhật ký
    repo::update_entry(&mut *tx, id, &input, actor.id)
        .await
        .map_err(entry_error)?;
    let after = load_entry(&mut tx, id).await?;
    record(&mut tx, actor, ENTRIES, id, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}

/// Bấm nhầm Vào làm: việc trở lại Chưa vào làm. Gửi lại lần nữa thì không làm gì.
pub async fn undo_start(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    // Bước 1: Việc đã báo xong thì phải mở lại trước
    let mut tx = db.begin().await?;
    let assignment = repo::find_assignment(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if assignment.status != WorkOrderStatus::InProgress {
        return Err(AppError::Conflict(
            "Việc này đã báo xong. Bấm \"Chưa xong, làm tiếp\" trước".into(),
        ));
    }

    // Bước 2: Xóa các lượt vào làm và ghi nhật ký
    for before in repo::lock_entries_of(&mut *tx, id).await? {
        repo::delete_entry(&mut *tx, before.id).await?;
        record(&mut tx, actor, ENTRIES, before.id, Some(&before), None).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Xóa lượt điểm danh nhầm.
pub async fn remove_entry(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = lock_entry(&mut tx, id).await?;
    repo::delete_entry(&mut *tx, id).await?;
    record(&mut tx, actor, ENTRIES, id, Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_workers(db: &PgPool) -> Result<Vec<Worker>, AppError> {
    Ok(repo::list_workers(db).await?)
}

pub async fn update_worker(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: WorkerInput,
) -> Result<Worker, AppError> {
    // Bước 1: Validate
    let input = WorkerInput {
        name: validate_name(&input.name)?,
        ..input
    };

    // Bước 2: Lưu và ghi nhật ký
    let mut tx = db.begin().await?;
    let before = repo::lock_worker(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let after = repo::update_worker(&mut *tx, id, &input)
        .await
        .map_err(|error| {
            AppError::on_unique(error, "Đã có thợ tên này, thêm biệt danh để phân biệt")
        })?;
    record(&mut tx, actor, "workers", id, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(after)
}

/// Thợ chọn từ danh sách, hoặc gõ tên. Tên đã có thì dùng lại người đó, kể cả khi đang bị ẩn.
async fn resolve_worker(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    input: &NewWorker,
) -> Result<Worker, AppError> {
    // Bước 1: Tìm thợ đã có
    let name = match (input.worker_id, &input.worker_name) {
        (Some(id), _) => {
            return repo::lock_worker(connection, id)
                .await?
                .ok_or_else(|| AppError::validation("Không còn thợ này trong danh sách"));
        }
        (None, Some(name)) => validate_name(name)?,
        (None, None) => return Err(AppError::validation("Chưa nhập tên thợ")),
    };
    let found = repo::lock_worker_by_name(&mut *connection, &name).await?;

    // Bước 2: Đang ẩn thì hiện lại, chưa có thì tạo
    let (before, after) = match found {
        Some(worker) if worker.is_active => return Ok(worker),
        Some(worker) => {
            let input = WorkerInput {
                name: worker.name.clone(),
                is_active: true,
            };
            let after = repo::update_worker(&mut *connection, worker.id, &input).await?;
            (Some(worker), after)
        }
        None => (
            None,
            repo::insert_worker(&mut *connection, &name, actor.id).await?,
        ),
    };
    record(
        connection,
        actor,
        "workers",
        after.id,
        before.as_ref(),
        Some(&after),
    )
    .await?;
    Ok(after)
}

fn own_entry(actor: &CurrentUser, entry: Attendance) -> Result<Attendance, AppError> {
    if entry.created_by == actor.id {
        Ok(entry)
    } else {
        Err(AppError::Conflict("Mã gửi đã được dùng".into()))
    }
}

async fn load_entry(connection: &mut PgConnection, id: Uuid) -> Result<Attendance, AppError> {
    repo::find_entry(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

async fn lock_entry(connection: &mut PgConnection, id: Uuid) -> Result<Attendance, AppError> {
    repo::lock_entries(connection, &[id])
        .await?
        .pop()
        .ok_or(AppError::NotFound)
}

fn vn_date(time: DateTime<Utc>) -> NaiveDate {
    (time + VN_OFFSET).date_naive()
}

fn validate_times(
    check_in_at: DateTime<Utc>,
    check_out_at: Option<DateTime<Utc>>,
) -> Result<(), AppError> {
    let latest = check_out_at.unwrap_or(check_in_at).max(check_in_at);
    if latest > Utc::now() + CLOCK_TOLERANCE {
        return Err(AppError::validation(
            "Giờ này chưa tới. Kiểm tra lại đồng hồ điện thoại",
        ));
    }
    let Some(check_out_at) = check_out_at else {
        return Ok(());
    };
    if check_out_at < check_in_at {
        return Err(AppError::validation("Giờ về phải sau giờ vào"));
    }
    if check_out_at - check_in_at > MAX_SHIFT {
        return Err(AppError::validation(
            "Quên bấm Về từ hôm trước. Mở lại ngày đó để nhập giờ về",
        ));
    }
    Ok(())
}

/// Bỏ khoảng trắng thừa để "Tuấn  A" và "Tuấn A" là một người.
fn validate_name(name: &str) -> Result<String, AppError> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.chars().count() {
        1..=100 => Ok(name),
        _ => Err(AppError::validation("Tên thợ phải từ 1 đến 100 ký tự")),
    }
}

fn entry_error(error: sqlx::Error) -> AppError {
    let is_foreign_key = error
        .as_database_error()
        .is_some_and(|source| source.is_foreign_key_violation());
    if is_foreign_key {
        return AppError::validation("Việc này không còn nữa, tải lại danh sách");
    }
    AppError::on_unique(error, "Người này đã vào làm rồi, tải lại danh sách")
}

async fn record<T: Serialize>(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    entity: &str,
    entity_id: Uuid,
    before: Option<&T>,
    after: Option<&T>,
) -> Result<(), AppError> {
    let action = match (before, after) {
        (None, _) => "create",
        (_, None) => "delete",
        _ => "update",
    };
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

#[cfg(test)]
mod tests {
    use super::*;

    fn time(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    #[test]
    fn work_date_follows_vietnam_time() {
        let date = |text| vn_date(time(text)).to_string();
        assert_eq!(date("2026-12-14T16:59:59Z"), "2026-12-14");
        assert_eq!(date("2026-12-14T17:00:00Z"), "2026-12-15");
        assert_eq!(date("2026-12-14T23:42:00Z"), "2026-12-15"); // 6 giờ 42 sáng
    }

    #[test]
    fn times_must_make_sense() {
        let check_in = time("2026-12-14T00:00:00Z");
        assert!(validate_times(check_in, None).is_ok());
        assert!(validate_times(check_in, Some(check_in + TimeDelta::hours(9))).is_ok());
        assert!(validate_times(check_in, Some(check_in - TimeDelta::minutes(1))).is_err());
        assert!(validate_times(check_in, Some(check_in + TimeDelta::hours(25))).is_err());
        assert!(validate_times(Utc::now() + TimeDelta::minutes(2), None).is_ok());
        assert!(validate_times(Utc::now() + TimeDelta::hours(1), None).is_err());
    }

    #[test]
    fn name_spaces_are_cleaned() {
        assert_eq!(validate_name("  Tuấn   Bến Tre ").unwrap(), "Tuấn Bến Tre");
        assert!(validate_name("   ").is_err());
    }
}
