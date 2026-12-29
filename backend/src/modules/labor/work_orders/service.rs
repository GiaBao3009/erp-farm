use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        Deduction, FinishQuestion, GroupMember, LaborReport, OpenAmount, PaidTotal, Payment,
        PaymentInput, PhotoChange, PlannedSupply, Pricing, PricingInput, PricingMethod,
        StatusInput, TaskInput, Wages, WorkOrder, WorkOrderDetail, WorkOrderFilter,
        WorkOrderStatus,
    },
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, LABOR_SALARIES, LABOR_WORK_ORDERS},
    },
    error::AppError,
    modules::{
        farm::farm_logs::{
            self,
            model::{FinishedWork, SuppliesUsed},
        },
        labor::{salaries, staff},
        warehouse::stock::{self, model::SupplyUse},
    },
    shared::{
        audit::{self, AuditEntry},
        money_source::validate_payer,
        month::month_bounds,
        number::validate_positive,
        pagination::{Page, PageQuery},
        period::Period,
    },
};

const AREA_UNIT: &str = "ha";
const LOGGED: &str = "Việc này đã ghi vào Nhật ký canh tác. \
                      Bấm \"Chưa xong, làm tiếp\" trước rồi mới sửa hoặc xóa";
const ALREADY_SAVED: &str = "Việc này đã được lưu ở lần bấm trước. Quay lại danh sách để sửa";
const LAST_ONE: &str = "Những người khác cùng việc này đã xong. Bấm Xong việc cho người này để nhập \
                        phân thuốc đã dùng, hoặc mở lại việc của một người khác trước";

pub async fn list(
    db: &PgPool,
    page: &PageQuery,
    filter: &WorkOrderFilter,
) -> Result<Page<WorkOrder>, AppError> {
    let limit = page.limit();
    let rows = repo::list(db, filter, limit + 1, page.offset()).await?;
    Ok(Page::from_rows(rows, limit))
}

pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<WorkOrderDetail, AppError> {
    Ok(WorkOrderDetail {
        order: repo::find_by_id(db, id).await?.ok_or(AppError::NotFound)?,
        same_unpriced_workers: repo::list_same_unpriced_names(db, id).await?,
        payments: repo::list_payments(db, id).await?,
    })
}

/// Đầu thẻ Tiền công: còn phải trả bao nhiêu, cho ai. Tháng này tính theo giờ Việt Nam.
pub async fn wages(db: &PgPool, actor: &CurrentUser) -> Result<Wages, AppError> {
    // Bước 1: Việc khoán, ai vào được trang này cũng xem được
    let jobs = repo::job_wages(db).await?;
    let (from, next) = month_bounds(staff::service::today(db).await?)?;
    let to = next.pred_opt().unwrap_or(next);
    let this_month = Period { from, to };
    let mut paid_this_month = paid_total(db, this_month).await?.amount;

    // Bước 2: Lương, chỉ khi được xem Lương
    let can_see_salaries = actor.permissions.allows(LABOR_SALARIES.code, Action::View);
    let mut salaries = None;
    let mut salary_due_amount = None;
    if can_see_salaries {
        let wages = salaries::service::wages(db).await?;
        let amounts = wages.due.iter().filter_map(|item| item.salary.amount);
        salary_due_amount = Some(amounts.sum::<Decimal>());
        paid_this_month += salaries::service::paid_total(db, this_month).await?.amount;
        salaries = Some(wages);
    }

    Ok(Wages {
        due_total: jobs.due_amount + salary_due_amount.unwrap_or_default(),
        jobs,
        salary_due_amount,
        salaries,
        paid_this_month,
    })
}

/// Cho trang Chi phí.
pub async fn open_amounts(db: &PgPool) -> Result<Vec<OpenAmount>, AppError> {
    Ok(repo::open_amounts(db).await?)
}

pub async fn paid_total(db: &PgPool, period: Period) -> Result<PaidTotal, AppError> {
    Ok(repo::paid_total(db, period).await?)
}

/// Cho trang Nhân công trong menu Chi phí.
pub async fn labor_report(db: &PgPool, period: Period) -> Result<LaborReport, AppError> {
    let workers = repo::list_worker_reports(db, period).await?;
    Ok(LaborReport {
        done_count: workers.iter().map(|w| w.done_count).sum(),
        done_amount: workers.iter().map(|w| w.done_amount).sum(),
        paid_amount: workers.iter().map(|w| w.paid_amount).sum(),
        unpaid_amount: workers.iter().map(|w| w.unpaid_amount).sum(),
        advance_amount: workers.iter().map(|w| w.advance_amount).sum(),
        unpriced_count: workers.iter().map(|w| w.unpriced_count).sum(),
        workers,
    })
}

/// Ghi việc cho một thợ, chạy trong transaction của module attendance. `task` phải qua
/// `validate_task`. Gửi lại cùng `request_id` (mất sóng, bấm hai lần) thì không tạo thêm.
pub async fn create(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    request_id: Uuid,
    worker_id: Uuid,
    task: &TaskInput,
) -> Result<WorkOrder, AppError> {
    // Bước 1: Lưu. Trùng request_id thì đối chiếu với việc đã ghi
    let inserted = repo::insert(&mut *connection, request_id, actor.id, worker_id, task)
        .await
        .map_err(write_error)?;
    let Some(id) = inserted else {
        return find_already_saved(connection, request_id, actor.id, worker_id, task).await;
    };

    // Bước 2: Ghi nhật ký
    let after = load(connection, id).await?;
    record(connection, actor, "create", None, Some(&after)).await?;
    Ok(after)
}

/// Ghi tiền khoán trọn gói ngay lúc giao việc. Gửi lại lần nữa mà cùng số tiền thì không làm gì.
pub async fn set_first_amount(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    order: &WorkOrder,
    amount: Decimal,
) -> Result<(), AppError> {
    // Bước 1: Chỉ người có quyền Sửa ở Tiền khoán mới được ghi tiền
    if !can_set_money(actor) {
        return Err(AppError::Forbidden("Bạn không có quyền ghi tiền khoán"));
    }

    // Bước 2: Đã có tiền từ lần bấm trước thì đối chiếu
    let pricing = calculate_pricing(PricingMethod::LumpSum, None, None, None, Some(amount))?;
    match order.amount {
        Some(saved) if saved == pricing.amount => return Ok(()),
        Some(_) => return Err(AppError::Conflict(ALREADY_SAVED.into())),
        None => {}
    }

    // Bước 3: Lưu và ghi nhật ký
    save_pricing(connection, actor, order.id, &pricing).await
}

/// Ghi vật tư dự kiến và ảnh cho các việc giống nhau. Chưa trừ kho. Việc đã xong thì giữ nguyên.
pub async fn set_attachments(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    ids: &[Uuid],
    planned: Option<&[SupplyUse]>,
    photo: &PhotoChange,
) -> Result<(), AppError> {
    // Bước 1: Vật tư dự kiến, thay cả danh sách
    if let Some(planned) = planned {
        repo::delete_planned(&mut *connection, ids).await?;
        for supply_use in planned {
            repo::insert_planned(&mut *connection, ids, supply_use)
                .await
                .map_err(|error| {
                    let message = "Vật tư đã chọn không còn trong Kho";
                    AppError::on_foreign_key(error, AppError::validation(message))
                })?;
        }
        for id in ids {
            let entry = AuditEntry {
                user_id: actor.id,
                action: "update",
                entity: "work_order_supplies",
                entity_id: *id,
                before: None,
                after: audit::snapshot(&planned)?,
            };
            audit::record(&mut *connection, entry).await?;
        }
    }

    // Bước 2: Ảnh. Ảnh cũ không còn ai dùng thì xóa
    let photo_id = match photo {
        PhotoChange::Keep => return Ok(()),
        PhotoChange::Remove => None,
        PhotoChange::Replace(photo) => {
            Some(repo::insert_photo(&mut *connection, actor.id, &photo.read()?).await?)
        }
    };
    repo::set_photo(&mut *connection, ids, photo_id).await?;
    repo::delete_unused_photos(&mut *connection).await?;
    Ok(())
}

pub async fn list_planned(db: &PgPool, ids: &[Uuid]) -> Result<Vec<PlannedSupply>, AppError> {
    Ok(repo::list_planned(db, ids).await?)
}

pub async fn photo(db: &PgPool, id: Uuid, is_small: bool) -> Result<Vec<u8>, AppError> {
    repo::find_photo(db, id, is_small)
        .await?
        .ok_or(AppError::NotFound)
}

/// Sửa việc, lô, ngày. Không đụng tới tiền.
pub async fn update_task(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: TaskInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let task = validate_task(input)?;

    // Bước 2: Đã thanh toán thì khóa. Đã trễ hạn thì chỉ người quản lý tiền khoán được dời ngày,
    // nếu không tổ trưởng dời hạn là giám đốc không thấy việc bị trễ nữa
    let mut tx = db.begin().await?;
    let group = repo::lock_group(&mut *tx, id).await?;
    let before = lock_unpaid(&mut tx, id).await?;
    let is_same_job = task.task_kind == before.task_kind
        && task.task_name == before.task_name
        && task.plot_id == before.plot_id
        && task.start_date == before.start_date;
    if !is_same_job && is_logged(&group, id) {
        return Err(AppError::Conflict(LOGGED.into()));
    }
    let is_date_changed = task.start_date != before.start_date || task.end_date != before.end_date;
    if before.is_late && is_date_changed && !can_set_money(actor) {
        return Err(AppError::validation(
            "Việc đã trễ hạn nên không đổi ngày được. Nhờ giám đốc đổi",
        ));
    }

    // Bước 3: Lưu và ghi nhật ký
    repo::update_task(&mut *tx, id, &task)
        .await
        .map_err(write_error)?;
    let after = load(&mut tx, id).await?;
    record(&mut tx, actor, "update", Some(&before), Some(&after)).await?;

    // Bước 4: Vật tư dự kiến và ảnh là của cả việc, nên sửa cho mọi người đang làm chung
    let ids: Vec<Uuid> = if is_same_job {
        group.iter().map(|member| member.id).collect()
    } else {
        vec![id]
    };
    let planned = task.supplies.as_deref();
    set_attachments(&mut tx, actor, &ids, planned, &task.photo).await?;

    // Bước 5: Người này sang việc khác, những người còn lại có thể đã xong hết
    if !is_same_job {
        log_without(&mut tx, actor, group, &before).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Ghi tiền khoán, có thể ghi luôn cho những người cùng việc, cùng lô, cùng ngày chưa có tiền.
pub async fn set_pricing(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PricingInput,
) -> Result<(), AppError> {
    // Bước 1: Validate và tính thành tiền
    let pricing = calculate_pricing(
        input.pricing_method,
        input.quantity,
        input.unit.as_deref(),
        input.unit_price,
        input.amount,
    )?;

    // Bước 2: Khóa việc này và những việc giống nó
    let mut tx = db.begin().await?;
    lock_unpaid(&mut tx, id).await?;
    let mut ids = vec![id];
    if input.apply_to_same {
        ids.extend(repo::lock_same_unpriced(&mut *tx, id).await?);
    }

    // Bước 3: Lưu và ghi nhật ký từng việc
    for id in ids {
        save_pricing(&mut tx, actor, id, &pricing).await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn save_pricing(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    id: Uuid,
    pricing: &Pricing,
) -> Result<(), AppError> {
    let before = load(connection, id).await?;
    if pricing.amount < before.paid_so_far {
        return Err(AppError::validation(
            "Tiền khoán không được ít hơn số đã trả cho thợ",
        ));
    }
    repo::update_pricing(&mut *connection, id, pricing).await?;
    let after = load(connection, id).await?;
    record(connection, actor, "update", Some(&before), Some(&after)).await
}

fn can_set_money(actor: &CurrentUser) -> bool {
    actor
        .permissions
        .allows(LABOR_WORK_ORDERS.code, Action::Update)
}

/// Hỏi trước khi báo xong. Chỉ hỏi người cuối cùng của việc có dùng phân thuốc, hoặc việc có ghi
/// vật tư dự kiến.
pub async fn finish_question(db: &PgPool, id: Uuid) -> Result<FinishQuestion, AppError> {
    let mut tx = db.begin().await?;
    let order = load(&mut tx, id).await?;
    let group = repo::lock_group(&mut *tx, id).await?;
    let is_last = group
        .iter()
        .all(|member| member.id == id || member.status != WorkOrderStatus::InProgress);
    let is_logged = group.iter().any(|member| member.farm_log_id.is_some());
    let planned = repo::list_planned(&mut *tx, &[id]).await?;
    let needs_supplies =
        is_last && !is_logged && (order.task_kind.needs_supplies() || !planned.is_empty());
    let last_sprays = farm_logs::service::last_sprays(db)
        .await?
        .into_iter()
        .filter(|spray| order.plot_id.is_none_or(|plot_id| plot_id == spray.plot_id))
        .collect();
    Ok(FinishQuestion {
        kind: order.task_kind,
        planned,
        last_sprays,
        supplies: if needs_supplies {
            Some(stock::service::list_active(db).await?)
        } else {
            None
        },
    })
}

/// Xong hết thì tự ghi nhật ký canh tác, mở lại thì hủy dòng nhật ký đó.
///
/// Chưa xong ⇄ đã xong → đã thanh toán. Thanh toán rồi thì khóa, không quay lại được.
pub async fn change_status(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: StatusInput,
) -> Result<WorkOrder, AppError> {
    // Bước 1: Khóa dòng, kiểm tra được phép chuyển
    let mut tx = db.begin().await?;
    let group = repo::lock_group(&mut *tx, id).await?;
    let before = lock_unpaid(&mut tx, id).await?;
    if before.status == input.status {
        return Ok(before);
    }
    let is_paying = input.status == WorkOrderStatus::Paid;
    let deduction = if is_paying {
        if before.status != WorkOrderStatus::Done {
            return Err(AppError::validation(
                "Việc chưa xong thì chưa thanh toán được",
            ));
        }
        let amount = before
            .amount
            .ok_or_else(|| AppError::validation("Chưa nhập tiền khoán nên chưa thanh toán được"))?;
        validate_deduction(&input, amount - before.paid_so_far)?
    } else {
        Deduction::default()
    };

    // Bước 2: Lưu và ghi nhật ký. Thanh toán thì phần còn lại thành lần trả cuối
    if is_paying {
        let payer = validate_payer(input.paid_from, &input.payer)?;
        let left = before.left_amount.unwrap_or_default() - deduction.amount;
        if !left.is_zero() {
            let source = (input.paid_from, payer.as_str());
            repo::insert_last_payment(&mut *tx, actor.id, id, left, source).await?;
        }
    }
    repo::update_status(&mut *tx, id, input.status, &deduction).await?;
    let after = load(&mut tx, id).await?;
    record(&mut tx, actor, "update", Some(&before), Some(&after)).await?;

    // Bước 3: Nhật ký canh tác
    match after.status {
        WorkOrderStatus::Done => {
            let group = repo::lock_group(&mut *tx, id).await?;
            log_finished(&mut tx, actor, &group, &after, input.supplies_used).await?;
        }
        WorkOrderStatus::InProgress => {
            if let Some(log_id) = group.iter().find_map(|member| member.farm_log_id) {
                farm_logs::service::cancel_in(&mut tx, actor, log_id).await?;
            }
        }
        WorkOrderStatus::Paid => {}
    }
    tx.commit().await?;
    Ok(after)
}

/// Hy chốt ngày 29/12/2026: trả thợ nhiều đợt, kể cả ứng trước khi xong việc.
/// Việc đã xong mà lần này trả hết thì thành đã thanh toán.
pub async fn pay(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: PaymentInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let note = input.note.trim();
    if note.chars().count() > 300 {
        return Err(AppError::validation("Ghi chú tối đa 300 ký tự"));
    }
    let input = PaymentInput {
        amount: validate_positive(input.amount, 0, "Số tiền")?,
        note: note.into(),
        payer: validate_payer(input.paid_from, &input.payer)?,
        ..input
    };

    // Bước 2: Khóa việc này. Gửi lại lần nữa thì không ghi thêm
    let mut tx = db.begin().await?;
    repo::lock_status(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if repo::is_payment_saved(&mut *tx, id, &input).await? {
        return Ok(());
    }
    let before = lock_unpaid(&mut tx, id).await?;
    let left = before
        .left_amount
        .ok_or_else(|| AppError::validation("Nhập tiền khoán trước rồi mới trả được"))?;
    if input.amount > left {
        return Err(AppError::validation(
            "Số tiền trả nhiều hơn số còn phải trả",
        ));
    }

    // Bước 3: Lưu và ghi nhật ký
    let payment = repo::insert_payment(&mut *tx, actor.id, id, &input)
        .await?
        .ok_or_else(|| AppError::Conflict("Mã gửi đã được dùng".into()))?;
    record_payment(&mut tx, actor, "create", None, Some(&payment)).await?;
    if input.amount == left && before.status == WorkOrderStatus::Done {
        let status = WorkOrderStatus::Paid;
        repo::update_status(&mut *tx, id, status, &Deduction::default()).await?;
        let after = load(&mut tx, id).await?;
        record(&mut tx, actor, "update", Some(&before), Some(&after)).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn remove_payment(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    payment_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    lock_unpaid(&mut tx, id).await?;
    let before = repo::delete_payment(&mut *tx, id, payment_id)
        .await?
        .ok_or(AppError::NotFound)?;
    record_payment(&mut tx, actor, "delete", Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

async fn record_payment(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&Payment>,
    after: Option<&Payment>,
) -> Result<(), AppError> {
    let Some(payment) = after.or(before) else {
        return Ok(());
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "work_order_payments",
        entity_id: payment.id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let group = repo::lock_group(&mut *tx, id).await?;
    let before = lock_unpaid(&mut tx, id).await?;
    if is_logged(&group, id) {
        return Err(AppError::Conflict(LOGGED.into()));
    }
    if !before.paid_so_far.is_zero() {
        return Err(AppError::Conflict(
            "Việc này đã có lần trả tiền cho thợ. Xóa các lần trả đó trước".into(),
        ));
    }
    repo::delete(&mut *tx, id).await.map_err(|error| {
        let message = "Người này đã được điểm danh cho việc này nên không xóa được. \
                       Xóa các lượt điểm danh trước";
        AppError::on_foreign_key(error, AppError::Conflict(message.into()))
    })?;
    repo::delete_unused_photos(&mut *tx).await?;
    record(&mut tx, actor, "delete", Some(&before), None).await?;
    log_without(&mut tx, actor, group, &before).await?;
    tx.commit().await?;
    Ok(())
}

pub fn validate_task(input: TaskInput) -> Result<TaskInput, AppError> {
    if input.end_date < input.start_date {
        return Err(AppError::validation(
            "Ngày kết thúc không được trước ngày bắt đầu",
        ));
    }
    let note = input.note.trim();
    if note.chars().count() > 1000 {
        return Err(AppError::validation("Ghi chú tối đa 1.000 ký tự"));
    }
    if let PhotoChange::Replace(photo) = &input.photo {
        photo.read()?;
    }
    Ok(TaskInput {
        supplies: input
            .supplies
            .map(farm_logs::service::validate_uses)
            .transpose()?,
        task_name: validate_text(&input.task_name, "Tên việc")?,
        note: note.into(),
        ..input
    })
}

fn is_logged(group: &[GroupMember], id: Uuid) -> bool {
    group
        .iter()
        .any(|member| member.id == id && member.farm_log_id.is_some())
}

/// Mọi người trong nhóm đã xong thì ghi một dòng nhật ký chung. Đã có dòng rồi (thêm người sau)
/// thì chỉ gắn thêm người vào. Ngày làm là ngày người cuối xong.
async fn log_finished(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    group: &[GroupMember],
    order: &WorkOrder,
    used: Option<SuppliesUsed>,
) -> Result<(), AppError> {
    // Bước 1: Còn người chưa xong thì chờ
    let Some(done_on) = group.iter().filter_map(|member| member.done_on).max() else {
        return Ok(());
    };
    if group
        .iter()
        .any(|member| member.status == WorkOrderStatus::InProgress)
    {
        return Ok(());
    }

    // Bước 2: Dùng lại dòng đã có, hoặc ghi dòng mới và trừ kho
    let log_id = if let Some(log_id) = group.iter().find_map(|member| member.farm_log_id) {
        log_id
    } else {
        let has_plan = !repo::list_planned(&mut *connection, &[order.id])
            .await?
            .is_empty();
        let used = match used {
            Some(used) => used,
            None if order.task_kind.needs_supplies() || has_plan => {
                return Err(AppError::Conflict("Chưa nhập phân thuốc đã dùng".into()));
            }
            None => SuppliesUsed {
                supplies: Vec::new(),
                quarantine_days: None,
            },
        };
        let work = FinishedWork {
            kind: order.task_kind,
            plot_id: order.plot_id,
            done_on,
            task_name: order.task_name.clone(),
            used,
        };
        farm_logs::service::create_for_work(connection, actor, work).await?
    };

    // Bước 3: Gắn mọi người vào dòng nhật ký
    let ids: Vec<Uuid> = group.iter().map(|member| member.id).collect();
    repo::set_farm_log(connection, &ids, log_id).await?;
    Ok(())
}

/// `left` vừa bị xóa hoặc chuyển sang việc khác khi chưa xong: nếu mọi người còn lại đã xong
/// thì ghi nhật ký cho họ.
async fn log_without(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    mut group: Vec<GroupMember>,
    left: &WorkOrder,
) -> Result<(), AppError> {
    if left.status != WorkOrderStatus::InProgress {
        return Ok(());
    }
    group.retain(|member| member.id != left.id);
    log_finished(connection, actor, &group, left, None)
        .await
        .map_err(|error| match error {
            AppError::Conflict(_) => AppError::Conflict(LAST_ONE.into()),
            other => other,
        })
}

async fn load(connection: &mut PgConnection, id: Uuid) -> Result<WorkOrder, AppError> {
    repo::find_by_id(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

async fn lock_unpaid(connection: &mut PgConnection, id: Uuid) -> Result<WorkOrder, AppError> {
    let status = repo::lock_status(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if status == WorkOrderStatus::Paid {
        return Err(AppError::Conflict(
            "Việc đã thanh toán nên không thay đổi được nữa".into(),
        ));
    }
    load(connection, id).await
}

/// Lần gửi trước đã lưu thành công. Nội dung lần này khác thì phải báo,
/// nếu không người dùng tưởng nội dung mới đã được lưu.
async fn find_already_saved(
    connection: &mut PgConnection,
    request_id: Uuid,
    created_by: Uuid,
    worker_id: Uuid,
    task: &TaskInput,
) -> Result<WorkOrder, AppError> {
    let id = repo::find_id_by_request(&mut *connection, request_id, created_by)
        .await?
        .ok_or_else(|| AppError::Conflict("Mã gửi đã được dùng".into()))?;
    let saved = load(connection, id).await?;
    let is_same = saved.worker_id == worker_id
        && saved.task_name == task.task_name
        && saved.task_kind == task.task_kind
        && saved.plot_id == task.plot_id
        && saved.start_date == task.start_date
        && saved.end_date == task.end_date
        && saved.note == task.note;
    if is_same {
        Ok(saved)
    } else {
        Err(AppError::Conflict(ALREADY_SAVED.into()))
    }
}

/// Công thức Hy chốt ngày 27/12/2026:
/// - Trọn gói: thành tiền là số nhập vào.
/// - Theo số lượng, diện tích: khối lượng x đơn giá, làm tròn tới 1 đồng, từ 0,5 thì lên.
fn calculate_pricing(
    method: PricingMethod,
    quantity: Option<Decimal>,
    unit: Option<&str>,
    unit_price: Option<Decimal>,
    amount: Option<Decimal>,
) -> Result<Pricing, AppError> {
    let missing = |label: &str| AppError::validation(format!("Chưa nhập {label}"));

    if method == PricingMethod::LumpSum {
        let amount = amount.ok_or_else(|| missing("số tiền"))?;
        return Ok(Pricing {
            method,
            quantity: None,
            unit: None,
            unit_price: None,
            amount: validate_positive(amount, 0, "Số tiền")?,
        });
    }

    let quantity = quantity.ok_or_else(|| missing("khối lượng"))?;
    let quantity = validate_positive(quantity, 3, "Khối lượng")?;
    let unit_price = unit_price.ok_or_else(|| missing("đơn giá"))?;
    let unit_price = validate_positive(unit_price, 0, "Đơn giá")?;
    let unit = match method {
        PricingMethod::Area => AREA_UNIT.into(),
        _ => validate_text(unit.unwrap_or_default(), "Đơn vị")?,
    };
    let amount =
        (quantity * unit_price).round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(Pricing {
        method,
        quantity: Some(quantity),
        unit: Some(unit),
        unit_price: Some(unit_price),
        amount: validate_positive(amount, 0, "Thành tiền")?,
    })
}

/// Hy chốt ngày 27/12/2026: app không tự trừ. Người trả tự nhập số trừ,
/// thực trả = thành tiền - số trừ.
fn validate_deduction(input: &StatusInput, amount: Decimal) -> Result<Deduction, AppError> {
    let Some(deduction) = input.deduction else {
        return Ok(Deduction::default());
    };
    let deduction = validate_positive(deduction, 0, "Số tiền trừ")?;
    if deduction > amount {
        return Err(AppError::validation(
            "Số tiền trừ không được lớn hơn số còn phải trả",
        ));
    }
    let reason = input.deduction_reason.trim();
    if !(1..=1000).contains(&reason.chars().count()) {
        return Err(AppError::validation(
            "Nhập lý do trừ tiền, tối đa 1.000 ký tự",
        ));
    }
    Ok(Deduction {
        amount: deduction,
        reason: reason.into(),
    })
}

fn validate_text(value: &str, label: &str) -> Result<String, AppError> {
    let value = value.trim();
    match value.chars().count() {
        1..=100 => Ok(value.into()),
        _ => Err(AppError::validation(format!(
            "{label} phải từ 1 đến 100 ký tự"
        ))),
    }
}

fn write_error(error: sqlx::Error) -> AppError {
    AppError::on_foreign_key(error, AppError::validation("Đồi đã chọn không còn tồn tại"))
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&WorkOrder>,
    after: Option<&WorkOrder>,
) -> Result<(), AppError> {
    let Some(order) = after.or(before) else {
        return Ok(());
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "work_orders",
        entity_id: order.id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(text: &str) -> Option<Decimal> {
        Some(text.parse().unwrap())
    }

    fn amount(method: PricingMethod, quantity: &str, unit_price: &str) -> Decimal {
        calculate_pricing(
            method,
            number(quantity),
            Some("cây"),
            number(unit_price),
            None,
        )
        .unwrap()
        .amount
    }

    #[test]
    fn lump_sum_keeps_the_entered_amount() {
        let pricing = calculate_pricing(
            PricingMethod::LumpSum,
            number("5"),
            Some("cây"),
            number("1000"),
            number("6000000"),
        )
        .unwrap();

        assert_eq!(pricing.amount, Decimal::from(6_000_000));
        assert_eq!((pricing.quantity, pricing.unit_price), (None, None));
    }

    #[test]
    fn amount_is_rounded_to_one_dong() {
        let area = PricingMethod::Area;
        assert_eq!(amount(area, "0.35", "1234567"), Decimal::from(432_098)); // 432.098,45
        assert_eq!(amount(area, "0.5", "1000001"), Decimal::from(500_001)); // 500.000,5
        assert_eq!(
            amount(PricingMethod::Quantity, "120", "15000"),
            Decimal::from(1_800_000)
        );
    }

    #[test]
    fn missing_or_invalid_numbers_are_rejected() {
        let quantity = PricingMethod::Quantity;
        for (count, price) in [
            (None, number("1000")),
            (number("2"), None),
            (number("0"), number("1000")),
            (number("-1"), number("1000")),
            (number("1.2345"), number("1000")),
            (number("2"), number("1000.5")),
        ] {
            assert!(calculate_pricing(quantity, count, Some("cây"), price, None).is_err());
        }
        assert!(calculate_pricing(PricingMethod::LumpSum, None, None, None, None).is_err());
    }
}
