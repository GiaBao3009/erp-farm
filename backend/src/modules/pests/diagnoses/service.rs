use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{Diagnosis, DiagnosisFilter, DiagnosisInput, NewDiagnosis, PlotOption},
    repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    shared::{
        audit::{self, AuditEntry},
        pagination::{Page, PageQuery},
    },
};

const ENTITY: &str = "pest_diagnoses";
/// Trùng với ràng buộc của bảng. Máy người dùng đã thu nhỏ ảnh nên thường chỉ vài trăm KB
const MAX_PHOTO_BYTES: usize = 1_500_000;
const MAX_THUMBNAIL_BYTES: usize = 60_000;
const JPEG_START: &[u8] = &[0xFF, 0xD8, 0xFF];

pub async fn list(
    db: &PgPool,
    filter: &DiagnosisFilter,
    page: &PageQuery,
) -> Result<Page<Diagnosis>, AppError> {
    let limit = page.limit();
    let days = filter.days.map(|days| days.clamp(1, 3650));
    let rows = repo::list(db, days, limit + 1, page.offset()).await?;
    let page = Page::from_rows(rows, limit);
    Ok(Page {
        items: page
            .items
            .into_iter()
            .map(|row| Diagnosis {
                id: row.id,
                plot_name: row.plot_name,
                hill_name: row.hill_name,
                note: row.note,
                thumbnail: STANDARD.encode(row.thumbnail),
                created_by_name: row.created_by_name,
                created_at: row.created_at,
            })
            .collect(),
        has_more: page.has_more,
    })
}

pub async fn plots(db: &PgPool) -> Result<Vec<PlotOption>, AppError> {
    Ok(repo::list_plots(db).await?)
}

pub async fn photo(db: &PgPool, id: Uuid) -> Result<Vec<u8>, AppError> {
    repo::find_photo(db, id).await?.ok_or(AppError::NotFound)
}

pub async fn create(
    db: &PgPool,
    actor: &CurrentUser,
    input: DiagnosisInput,
) -> Result<(), AppError> {
    // Bước 1: Validate
    let input = validate(input)?;

    // Bước 2: Lưu ảnh. Trùng request_id là máy người dùng gửi lại, ảnh đã có rồi
    let mut tx = db.begin().await?;
    let inserted = repo::insert(&mut *tx, actor.id, &input)
        .await
        .map_err(|error| {
            AppError::on_foreign_key(error, AppError::validation("Đồi không còn tồn tại"))
        })?;
    let Some(id) = inserted else {
        return Ok(());
    };

    // Bước 3: Ghi nhật ký chỉnh sửa
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "create",
            entity: ENTITY,
            entity_id: id,
            before: None,
            after: Some(serde_json::json!({ "plotId": input.plot_id, "note": input.note })),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn remove(db: &PgPool, actor: &CurrentUser, id: Uuid) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    let before = repo::delete(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "delete",
            entity: ENTITY,
            entity_id: id,
            before: audit::snapshot(&before)?,
            after: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

fn validate(input: DiagnosisInput) -> Result<NewDiagnosis, AppError> {
    let note = input.note.trim();
    if note.chars().count() > 500 {
        return Err(AppError::validation("Ghi chú tối đa 500 ký tự"));
    }
    Ok(NewDiagnosis {
        request_id: input.request_id,
        plot_id: input.plot_id,
        note: note.into(),
        photo: read_jpeg(&input.photo, MAX_PHOTO_BYTES)?,
        thumbnail: read_jpeg(&input.thumbnail, MAX_THUMBNAIL_BYTES)?,
    })
}

fn read_jpeg(text: &str, max_bytes: usize) -> Result<Vec<u8>, AppError> {
    let bytes = STANDARD
        .decode(text)
        .ok()
        .filter(|bytes| bytes.starts_with(JPEG_START))
        .ok_or_else(|| AppError::validation("Không đọc được ảnh, hãy chọn ảnh khác"))?;
    if bytes.len() > max_bytes {
        return Err(AppError::validation("Ảnh quá lớn, hãy chọn ảnh khác"));
    }
    Ok(bytes)
}
