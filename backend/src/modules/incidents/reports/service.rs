use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    model::{
        Incident, IncidentFilter, IncidentInput, IncidentSnapshot, OpenCount, OpenIncident,
        PlotOption, ResolutionInput,
    },
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    push::{self, service::Message},
    shared::{
        audit::{self, AuditEntry},
        pagination::{Page, PageQuery},
        photo::PhotoInput,
        text::validate_text,
    },
    state::AppState,
};

pub async fn list(
    db: &PgPool,
    filter: &IncidentFilter,
    page: &PageQuery,
) -> Result<Page<Incident>, AppError> {
    let limit = page.limit();
    let rows = repo::list(db, filter.is_resolved, limit + 1, page.offset()).await?;
    let page = Page::from_rows(rows, limit);
    Ok(Page {
        items: page
            .items
            .into_iter()
            .map(|row| Incident {
                id: row.id,
                description: row.description,
                hill_name: row.hill_name,
                thumbnail: row.thumbnail.map(|bytes| STANDARD.encode(bytes)),
                created_by_name: row.created_by_name,
                created_at: row.created_at,
                resolved_by_name: row.resolved_by_name,
                resolved_at: row.resolved_at,
                resolution_note: row.resolution_note,
            })
            .collect(),
        has_more: page.has_more,
    })
}

pub async fn open_count(db: &PgPool) -> Result<OpenCount, AppError> {
    Ok(OpenCount {
        count: repo::count_open(db).await?,
    })
}

pub async fn plots(db: &PgPool) -> Result<Vec<PlotOption>, AppError> {
    Ok(repo::list_plots(db).await?)
}

pub async fn photo(db: &PgPool, id: Uuid) -> Result<Vec<u8>, AppError> {
    repo::find_photo(db, id).await?.ok_or(AppError::NotFound)
}

pub async fn create(
    state: &AppState,
    actor: &CurrentUser,
    input: IncidentInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let description = validate_text(&input.description, 500, "Mô tả sự cố")?;
    let photo = input.photo.as_ref().map(PhotoInput::read).transpose()?;

    // Bước 2: Lưu. Trùng request_id là máy người dùng gửi lại, sự cố đã có rồi
    let mut tx = state.db.begin().await?;
    let inserted = repo::insert(
        &mut *tx,
        actor.id,
        input.request_id,
        &description,
        input.plot_id,
        photo.as_ref(),
    )
    .await
    .map_err(|error| {
        AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
    })?;
    let Some(id) = inserted else {
        return Ok(());
    };

    // Bước 3: Ghi lịch sử chỉnh sửa
    let after = lock(&mut tx, id).await?;
    record(&mut tx, actor, "create", id, None, Some(&after)).await?;
    let hill_name = match input.plot_id {
        Some(plot_id) => repo::find_hill_name(&mut *tx, plot_id).await?,
        None => None,
    };
    tx.commit().await?;

    // Bước 4: Báo về điện thoại những người xem được sổ Sự cố
    let title = match hill_name {
        Some(hill_name) => format!("Có sự cố ở {hill_name}"),
        None => "Có sự cố mới".into(),
    };
    push::service::notify_incident(
        state,
        actor.id,
        Message {
            title,
            body: format!("{}: {description}", actor.full_name),
            url: "/incidents/reports/get-list",
        },
    );
    Ok(())
}

/// Đánh dấu đã xử lý, hoặc mở lại.
pub async fn set_resolved(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: ResolutionInput,
) -> Result<(), AppError> {
    // Bước 1: Validate. Mở lại thì bỏ ghi chú cũ
    let note = if input.is_resolved {
        input.note.trim()
    } else {
        ""
    };
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }

    // Bước 2: Đã ở đúng trạng thái đó (bấm hai lần) thì thôi, giữ người và giờ cũ
    let mut tx = db.begin().await?;
    let before = lock(&mut tx, id).await?;
    if before.resolved_at.is_some() == input.is_resolved {
        return Ok(());
    }

    // Bước 3: Lưu và ghi lịch sử chỉnh sửa
    let resolved_by = input.is_resolved.then_some(actor.id);
    let after = repo::set_resolved(&mut *tx, id, resolved_by, note).await?;
    record(&mut tx, actor, "update", id, Some(&before), Some(&after)).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = lock(&mut tx, id).await?;
    repo::delete(&mut *tx, id).await?;
    record(&mut tx, actor, "delete", id, Some(&before), None).await?;
    tx.commit().await?;
    Ok(())
}

async fn lock(connection: &mut PgConnection, id: Uuid) -> Result<IncidentSnapshot, AppError> {
    repo::lock(connection, id).await?.ok_or(AppError::NotFound)
}

async fn record(
    connection: &mut PgConnection,
    actor: &CurrentUser,
    action: &str,
    entity_id: Uuid,
    before: Option<&IncidentSnapshot>,
    after: Option<&IncidentSnapshot>,
) -> Result<(), AppError> {
    let entry = AuditEntry {
        user_id: actor.id,
        action,
        entity: "incidents",
        entity_id,
        before: before.map(audit::snapshot).transpose()?.flatten(),
        after: after.map(audit::snapshot).transpose()?.flatten(),
    };
    audit::record(connection, entry).await?;
    Ok(())
}

pub async fn list_open(db: &PgPool, limit: i64) -> Result<Vec<OpenIncident>, AppError> {
    Ok(repo::list_open(db, limit).await?)
}
