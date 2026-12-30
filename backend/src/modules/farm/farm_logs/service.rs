use chrono::NaiveDate;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        FarmLog, FarmLogFilter, FarmLogInput, FarmLogKind, FarmLogOptions, FarmLogRow,
        FinishedWork, JournalWork, LastDone, LastSpray, Quarantine, RecentWork, SavedLog,
        TimelineWork, UsedSupply,
    },
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::warehouse::stock::{self, model::SupplyUse},
    shared::{
        audit::{self, AuditEntry},
        number::validate_positive,
        pagination::{Page, PageQuery},
    },
};

const MAX_SUPPLIES: usize = 20;

pub async fn list(
    db: &PgPool,
    filter: &FarmLogFilter,
    page: &PageQuery,
) -> Result<Page<FarmLog>, AppError> {
    let limit = page.limit();
    let today = repo::today(db).await?;
    let rows = repo::list(db, today, filter, limit + 1, page.offset()).await?;
    let page = Page::from_rows(rows, limit);
    Ok(Page {
        items: with_supplies(db, page.items).await?,
        has_more: page.has_more,
    })
}

async fn with_supplies(db: &PgPool, rows: Vec<FarmLogRow>) -> Result<Vec<FarmLog>, AppError> {
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut supplies = repo::list_used_supplies(db, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| FarmLog {
            supplies: supplies
                .extract_if(.., |supply| supply.farm_log_id == row.id)
                .map(|supply| UsedSupply {
                    name: supply.name,
                    unit: supply.unit,
                    quantity: supply.quantity,
                    moa_groups: supply.moa_groups,
                })
                .collect(),
            id: row.id,
            kind: row.kind,
            plot_name: row.plot_name,
            hill_name: row.hill_name,
            done_on: row.done_on,
            quarantine_until: row.quarantine_until,
            is_quarantined: row.is_quarantined,
            note: row.note,
            workers: row.workers,
            created_by_name: row.created_by_name,
            is_cancelled: row.is_cancelled,
        })
        .collect())
}

/// Hôm nay theo giờ Việt Nam.
pub async fn today(db: &PgPool) -> Result<NaiveDate, AppError> {
    Ok(repo::today(db).await?)
}

pub async fn options(db: &PgPool) -> Result<FarmLogOptions, AppError> {
    Ok(FarmLogOptions {
        plots: repo::list_plots(db).await?,
        supplies: stock::service::list_active(db).await?,
        last_sprays: last_sprays(db).await?,
    })
}

/// Hy chốt 28/12/2026: chỉ so với lần phun liền trước ở đồi đó, trùng nhóm thì nhắc, vẫn cho lưu.
pub async fn last_sprays(db: &PgPool) -> Result<Vec<LastSpray>, AppError> {
    Ok(repo::list_last_sprays(db).await?)
}

/// Việc gần nhất của từng loại, cho pop-up Lịch sử ở Tổng quan.
pub async fn recent(db: &PgPool, today: NaiveDate) -> Result<Vec<RecentWork>, AppError> {
    Ok(repo::list_recent(db, today).await?)
}

/// Nhật ký cho Hỏi AI: các dòng từ ngày `since`, và lần cuối của từng loại việc ở từng đồi.
pub async fn journal(
    db: &PgPool,
    since: NaiveDate,
) -> Result<(Vec<JournalWork>, Vec<LastDone>), AppError> {
    let works = repo::list_journal(db, since).await?;
    Ok((works, repo::list_last_done(db).await?))
}

/// Những việc mới làm, mới nhất đứng đầu.
pub async fn timeline(db: &PgPool, limit: i64) -> Result<Vec<TimelineWork>, AppError> {
    Ok(repo::list_timeline(db, limit).await?)
}

/// Các đồi đang cách ly thuốc.
pub async fn quarantines(db: &PgPool, today: NaiveDate) -> Result<Vec<Quarantine>, AppError> {
    Ok(repo::list_quarantines(db, today).await?)
}

/// Ghi nhật ký và xuất kho trong cùng một transaction: thiếu hàng thì không ghi gì cả.
pub async fn create(db: &PgPool, actor: &CurrentUser, input: FarmLogInput) -> Result<(), AppError> {
    // Bước 1: Validate
    let request_id = input.request_id;
    let (log, uses) = validate(input)?;
    let mut tx = db.begin().await?;
    if log.done_on > repo::today(&mut *tx).await? {
        return Err(AppError::validation("Ngày không được sau hôm nay"));
    }

    // Bước 2: Ghi nhật ký. Trùng request_id thì đối chiếu với dòng đã ghi
    let inserted = repo::insert(&mut *tx, Some(request_id), actor.id, &log)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
        })?;
    let Some(id) = inserted else {
        let saved = repo::find_by_request(&mut *tx, request_id, actor.id).await?;
        let saved_uses = repo::list_uses_by_request(&mut *tx, request_id).await?;
        return if saved.as_ref() == Some(&log) && saved_uses == uses {
            Ok(())
        } else {
            Err(AppError::Conflict(
                "Nhật ký này đã được lưu ở lần bấm trước. Quay lại danh sách để xem".into(),
            ))
        };
    };

    record(&mut tx, actor, "create", id, Some(&log)).await?;

    // Bước 3: Xuất kho
    stock::service::issue_for_farm_log(&mut tx, actor, id, (log.plot_id, log.done_on), &uses)
        .await?;
    tx.commit().await?;
    Ok(())
}

/// Ghi nhật ký cho việc khoán đã xong, chạy trong transaction của module work_orders.
pub async fn create_for_work(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    work: FinishedWork,
) -> Result<Uuid, AppError> {
    // Bước 1: Validate
    let log = SavedLog {
        kind: work.kind,
        plot_id: work.plot_id,
        done_on: work.done_on,
        quarantine_days: validate_quarantine(work.kind, work.used.quarantine_days)?,
        note: work.task_name,
    };
    let uses = validate_uses(work.used.supplies)?;

    // Bước 2: Ghi nhật ký và xuất kho
    let id = repo::insert(&mut *connection, None, actor.id, &log)
        .await?
        .ok_or_else(|| AppError::Conflict("Mã gửi đã được dùng".into()))?;
    record(connection, actor, "create", id, Some(&log)).await?;
    let place = (log.plot_id, log.done_on);
    stock::service::issue_for_farm_log(connection, actor, id, place, &uses).await?;
    Ok(id)
}

/// Hủy dòng ghi sai: giữ lại trên nhật ký, trả hàng về kho.
pub async fn cancel(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    cancel_in(&mut tx, actor, id).await?;
    tx.commit().await?;
    Ok(())
}

/// Như trên, chạy trong transaction có sẵn khi mở lại việc khoán.
pub async fn cancel_in(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<(), AppError> {
    let is_cancelled_now = repo::cancel(&mut *connection, id, actor.id)
        .await?
        .ok_or(AppError::NotFound)?;
    if !is_cancelled_now {
        return Err(AppError::Conflict("Nhật ký này đã hủy rồi".into()));
    }
    record(connection, actor, "cancel", id, None).await?;
    stock::service::reverse_for_farm_log(connection, actor, id).await
}

/// Hủy thì dòng nhật ký vẫn còn nguyên trong `farm_logs`, nên chỉ ghi ai hủy.
async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    id: Uuid,
    log: Option<&SavedLog>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "farm_logs",
        entity_id: id,
        before: None,
        after: log.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

fn validate(input: FarmLogInput) -> Result<(SavedLog, Vec<SupplyUse>), AppError> {
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    Ok((
        SavedLog {
            kind: input.kind,
            plot_id: Some(input.plot_id),
            done_on: input.done_on,
            quarantine_days: validate_quarantine(input.kind, input.quarantine_days)?,
            note: note.into(),
        },
        validate_uses(input.supplies)?,
    ))
}

fn validate_quarantine(kind: FarmLogKind, days: Option<i32>) -> Result<Option<i32>, AppError> {
    if let Some(days) = days {
        if !kind.has_quarantine() {
            return Err(AppError::validation(
                "Chỉ phun thuốc và xử lý ra hoa mới có ngày cách ly",
            ));
        }
        stock::service::validate_quarantine_days(days)?;
    }
    Ok(days)
}

/// Xếp theo vật tư để hai người ghi cùng lúc khóa kho theo cùng thứ tự.
pub fn validate_uses(uses: Vec<SupplyUse>) -> Result<Vec<SupplyUse>, AppError> {
    if uses.len() > MAX_SUPPLIES {
        return Err(AppError::validation("Mỗi lần ghi tối đa 20 vật tư"));
    }
    let mut uses = uses
        .into_iter()
        .map(|supply_use| {
            Ok(SupplyUse {
                quantity: validate_positive(supply_use.quantity, 3, "Số lượng")?,
                ..supply_use
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    uses.sort_by_key(|supply_use| supply_use.supply_id);
    if uses
        .windows(2)
        .any(|pair| pair[0].supply_id == pair[1].supply_id)
    {
        return Err(AppError::validation("Mỗi vật tư chỉ chọn một lần"));
    }
    Ok(uses)
}
