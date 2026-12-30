use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        HillInput, HillSummary, HillTrees, HillWithPlots, PlotsToday, TreeBook, TreeChange,
        TreeChangeInput, TreeChangeKind,
    },
    repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, FARM_FARM_LOGS},
    },
    error::AppError,
    modules::labor::{attendance, staff},
    shared::{
        audit::{self, AuditEntry},
        number::validate_positive,
        photo::PhotoInput,
    },
};

const DUPLICATE_HILL: &str = "Đã có đồi tên này";

/// Nhật ký gần nhất chỉ gửi cho người được xem Nhật ký canh tác.
pub async fn list(db: &PgPool, actor: &CurrentUser) -> Result<Vec<HillSummary>, AppError> {
    let hills = repo::list_hills(db).await?;
    let mut plots = repo::list_plots(db).await?;
    let missing = repo::list_hill_missing(db).await?;
    let mut last_logs = if actor.permissions.allows(FARM_FARM_LOGS.code, Action::View) {
        repo::list_last_logs(db).await?
    } else {
        Vec::new()
    };
    Ok(hills
        .into_iter()
        .map(|hill| {
            let last_log = last_logs
                .iter()
                .position(|log| log.hill_id == hill.id)
                .map(|index| last_logs.swap_remove(index));
            let own = plots.extract_if(.., |plot| plot.hill_id == hill.id);
            HillSummary {
                missing_total: missing
                    .iter()
                    .find(|item| item.hill_id == hill.id)
                    .map_or(0, |item| item.missing),
                last_log,
                hill: HillWithPlots {
                    plots: own.collect(),
                    hill,
                },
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
    let input = validate_hill(input, repo::today(db).await?)?;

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
    let input = validate_hill(input, repo::today(db).await?)?;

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

/// Số cây từng đồi, cho Hỏi AI.
pub async fn hill_trees(db: &PgPool) -> Result<Vec<HillTrees>, AppError> {
    Ok(repo::list_hill_trees(db).await?)
}

pub async fn trees(db: &PgPool, plot_id: Uuid) -> Result<TreeBook, AppError> {
    let summary = repo::find_tree_summary(db, plot_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(TreeBook {
        hill_name: summary.hill_name,
        tree_count: summary.tree_count,
        dead_total: summary.dead_total,
        replanted_total: summary.replanted_total,
        missing_total: summary.missing_total,
        missing: repo::list_tree_changes(db, plot_id, true).await?,
        changes: repo::list_tree_changes(db, plot_id, false).await?,
    })
}

pub async fn tree_photo(db: &PgPool, id: Uuid) -> Result<Vec<u8>, AppError> {
    repo::find_tree_photo(db, id)
        .await?
        .ok_or(AppError::NotFound)
}

/// Hy chốt 29/12/2026: cây chết ghi vị trí, dặm thì chọn đúng chỗ đó để biết còn chỗ nào chưa dặm.
/// Hy chốt 28/12/2026: mỗi đồi ghi số cây đang sống, mỗi lần chết hoặc trồng dặm ghi thêm một dòng.
pub async fn add_tree_change(
    db: &PgPool,
    actor: &CurrentUser,
    input: TreeChangeInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    if input.place.trim().chars().count() > 200 {
        return Err(AppError::validation("Vị trí tối đa 200 ký tự"));
    }
    if input.kind == TreeChangeKind::Dead && input.dead_change_id.is_some() {
        return Err(AppError::validation("Chỉ trồng dặm mới chọn chỗ cây chết"));
    }
    let photo = input.photo.as_ref().map(PhotoInput::read).transpose()?;
    if !(1..=100_000).contains(&input.quantity) {
        return Err(AppError::validation("Số cây phải từ 1 đến 100.000"));
    }
    if input.changed_on > repo::today(db).await? {
        return Err(AppError::validation("Ngày không được sau hôm nay"));
    }

    // Bước 2: Lưu dòng. Trùng request_id là máy người dùng gửi lại, dòng đã có rồi
    let mut tx = db.begin().await?;
    let living = lock_tree_count(&mut tx, input.plot_id).await?;
    let dead = match input.dead_change_id {
        Some(id) => Some(find_dead_change(&mut tx, id, &input).await?),
        None => None,
    };
    let place = dead.as_ref().map_or(input.place.trim(), |dead| &dead.place);
    let Some(id) =
        repo::insert_tree_change(&mut *tx, actor.id, &input, note, place, photo.as_ref()).await?
    else {
        return Ok(());
    };
    // So sau khi thêm, để máy gửi lại dòng đã lưu không bị báo là dặm quá số
    if dead.is_some_and(|dead| input.quantity > dead.missing) {
        return Err(AppError::validation(
            "Trồng dặm nhiều hơn số cây chưa dặm ở chỗ đó",
        ));
    }

    // Bước 3: Cộng trừ số cây đang sống
    let living = match input.kind {
        TreeChangeKind::Dead => living - input.quantity,
        TreeChangeKind::Replanted => living + input.quantity,
    };
    if living < 0 {
        return Err(AppError::validation(
            "Số cây chết nhiều hơn số cây đang sống của đồi",
        ));
    }
    repo::set_tree_count(&mut *tx, input.plot_id, living).await?;

    // Bước 4: Ghi lịch sử chỉnh sửa
    let change = find_tree_change(&mut tx, id).await?;
    record_tree_change(&mut tx, actor, "create", None, Some(&change)).await?;
    tx.commit().await?;
    Ok(())
}

/// Xóa dòng ghi sai: trả lại số cây như trước khi ghi.
pub async fn remove_tree_change(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<(), AppError> {
    // Bước 1: Khóa đồi trước rồi mới xóa dòng, để hai người cùng xóa không cộng trừ hai lần
    let mut tx = db.begin().await?;
    let change = find_tree_change(&mut tx, id).await?;
    let living = lock_tree_count(&mut tx, change.plot_id).await?;
    let is_deleted = repo::delete_tree_change(&mut *tx, id)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(
                error,
                AppError::Conflict(
                    "Chỗ này đã dặm rồi. Hãy xóa dòng trồng dặm của chỗ này trước".into(),
                ),
            )
        })?;
    if !is_deleted {
        return Err(AppError::NotFound);
    }

    // Bước 2: Cộng trừ ngược lại
    let living = match change.kind {
        TreeChangeKind::Dead => living + change.quantity,
        TreeChangeKind::Replanted => living - change.quantity,
    };
    if living < 0 {
        return Err(AppError::Conflict(
            "Không xóa được: số cây đang sống sẽ nhỏ hơn 0".into(),
        ));
    }
    repo::set_tree_count(&mut *tx, change.plot_id, living).await?;
    record_tree_change(&mut tx, actor, "delete", Some(&change), None).await?;
    tx.commit().await?;
    Ok(())
}

/// Khóa số cây đang sống của đồi. Chưa ghi số cây thì chưa cộng trừ được.
async fn lock_tree_count(connection: &mut PgConnection, plot_id: Uuid) -> Result<i32, AppError> {
    repo::lock_tree_count(connection, plot_id)
        .await?
        .ok_or(AppError::NotFound)?
        .ok_or_else(|| AppError::validation("Đồi chưa có số cây. Hãy sửa đồi và ghi số cây trước"))
}

/// Dòng cây chết được dặm, phải cùng đồi và không sau ngày dặm.
async fn find_dead_change(
    connection: &mut PgConnection,
    id: Uuid,
    input: &TreeChangeInput,
) -> Result<TreeChange, AppError> {
    let dead = repo::find_tree_change(connection, id)
        .await?
        .filter(|dead| dead.kind == TreeChangeKind::Dead && dead.plot_id == input.plot_id)
        .ok_or_else(|| AppError::validation("Chỗ cây chết này không còn, hãy tải lại"))?;
    if input.changed_on < dead.changed_on {
        return Err(AppError::validation(
            "Ngày trồng dặm không được trước ngày cây chết",
        ));
    }
    Ok(dead)
}

async fn find_tree_change(connection: &mut PgConnection, id: Uuid) -> Result<TreeChange, AppError> {
    repo::find_tree_change(connection, id)
        .await?
        .ok_or(AppError::NotFound)
}

async fn record_tree_change(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    before: Option<&TreeChange>,
    after: Option<&TreeChange>,
) -> Result<(), AppError> {
    let Some(saved) = after.or(before) else {
        return Ok(());
    };
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "tree_changes",
        entity_id: saved.id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

async fn lock_hill(connection: &mut PgConnection, id: Uuid) -> Result<HillWithPlots, AppError> {
    let hill = repo::lock_hill(&mut *connection, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let plots = repo::list_hill_plots(connection, id).await?;
    Ok(HillWithPlots { hill, plots })
}

fn validate_hill(input: HillInput, today: NaiveDate) -> Result<HillInput, AppError> {
    if input.tree_count.is_some_and(|count| count < 0) {
        return Err(AppError::validation("Số cây không được âm"));
    }
    if input
        .planting_year
        .is_some_and(|year| !(1900..=2200).contains(&year))
    {
        return Err(AppError::validation("Năm trồng không hợp lệ"));
    }
    if let Some(month) = input.planting_month {
        if !(1..=12).contains(&month) {
            return Err(AppError::validation("Tháng trồng phải từ 1 đến 12"));
        }
        let year = input
            .planting_year
            .ok_or_else(|| AppError::validation("Có tháng trồng thì phải ghi năm trồng"))?;
        // Trồng ở tương lai thì tuổi cây ra số âm
        if (year, month) > (today.year(), today.month().cast_signed()) {
            return Err(AppError::validation("Tháng trồng không được sau tháng này"));
        }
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
