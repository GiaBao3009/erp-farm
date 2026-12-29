use std::collections::HashMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{
        Diagnosis, DiagnosisFilter, DiagnosisInput, DiagnosisState, DiseaseInput, Guess,
        NewDiagnosis, PestSummary, PlotOption,
    },
    prompt, repo,
};
use crate::{
    auth::model::CurrentUser,
    error::AppError,
    modules::{
        ai::assistant::client::{GeminiClient, Media, Question},
        settings::ai_models::{self, model::AiTask},
    },
    shared::{
        audit::{self, AuditEntry},
        pagination::{Page, PageQuery},
        photo::{MAX_PHOTO_BYTES, MAX_THUMBNAIL_BYTES, read_jpeg},
    },
};

const ENTITY: &str = "pest_diagnoses";
/// Số ảnh vườn gửi kèm mỗi lần hỏi. Thêm ảnh là thêm tiền và chờ lâu hơn
const MAX_SAMPLES: i64 = 4;
const MAX_DISEASE_CHARS: usize = 60;

pub async fn list(
    db: &PgPool,
    filter: &DiagnosisFilter,
    page: &PageQuery,
) -> Result<Page<Diagnosis>, AppError> {
    let limit = page.limit();
    let days = filter.days.map(|days| days.clamp(1, 3650));
    let is_known = filter.state.map(|state| state == DiagnosisState::Known);
    let rows = repo::list(db, days, is_known, limit + 1, page.offset()).await?;
    let page = Page::from_rows(rows, limit);
    let ids: Vec<Uuid> = page.items.iter().map(|row| row.id).collect();
    let mut guesses: HashMap<Uuid, Vec<Guess>> = HashMap::new();
    for row in repo::list_guesses(db, &ids).await? {
        guesses.entry(row.diagnosis_id).or_default().push(Guess {
            disease: row.disease,
            check: row.check_text,
        });
    }
    Ok(Page {
        items: page
            .items
            .into_iter()
            .map(|row| {
                let guesses = guesses.remove(&row.id).unwrap_or_default();
                Diagnosis {
                    id: row.id,
                    plot_name: row.plot_name,
                    hill_name: row.hill_name,
                    note: row.note,
                    thumbnail: STANDARD.encode(row.thumbnail),
                    created_by_name: row.created_by_name,
                    created_at: row.created_at,
                    is_asked: row.is_asked,
                    is_right: is_right(&guesses, &row.disease),
                    guesses,
                    sample_count: row.sample_count,
                    disease: row.disease,
                    is_unsure: row.is_unsure,
                    verified_by_name: row.verified_by_name,
                    verified_at: row.verified_at,
                }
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

pub async fn summary(db: &PgPool, ai: &GeminiClient) -> Result<PestSummary, AppError> {
    let counts = repo::count(db).await?;
    Ok(PestSummary {
        is_enabled: ai.is_enabled(),
        checked_count: counts.checked_count,
        right_count: counts.right_count,
        waiting_count: counts.waiting_count,
    })
}

/// Hỏi AI nghi bệnh gì. Chỉ gửi ảnh, không gửi ghi chú, tên đồi, tên người chụp.
/// Đã có câu trả lời thì không hỏi lại, để không tốn tiền.
pub async fn ask(db: &PgPool, ai: &GeminiClient, id: Uuid) -> Result<(), AppError> {
    // Bước 1: Lấy ảnh cần hỏi và vài ảnh đã rõ bệnh của vườn
    let photo = STANDARD.encode(photo(db, id).await?);
    if repo::has_guesses(db, id).await? {
        return Ok(());
    }
    let samples: Vec<(String, String)> = repo::list_samples(db, id, MAX_SAMPLES)
        .await?
        .into_iter()
        .map(|sample| (sample.disease, STANDARD.encode(sample.photo)))
        .collect();

    // Bước 2: Hỏi AI. Không giữ kết nối database trong lúc chờ
    let model = ai_models::service::model_for(db, AiTask::Pest).await?;
    let names: Vec<&str> = samples
        .iter()
        .map(|(disease, _)| disease.as_str())
        .collect();
    let answer = ai
        .ask(Question {
            model: &model,
            instruction: prompt::GUESS,
            text: &prompt::describe_photos(&names),
            media: std::iter::once(&photo)
                .chain(samples.iter().map(|(_, data)| data))
                .map(|data| Media {
                    mime_type: "image/jpeg",
                    data,
                })
                .collect(),
            schema: prompt::schema(),
        })
        .await?;
    let medicines = repo::list_medicine_names(db).await?;
    let guesses = prompt::read(&answer, &medicines).ok_or(AppError::Unavailable(
        "AI trả lời không đọc được, hãy thử lại",
    ))?;

    // Bước 3: Ghi câu trả lời. Người khác vừa hỏi xong thì giữ câu của họ
    let mut tx = db.begin().await?;
    let sample_count = i32::try_from(samples.len()).unwrap_or_default();
    if !repo::mark_asked(&mut *tx, id, sample_count).await? {
        return Err(AppError::NotFound);
    }
    if repo::has_guesses(&mut *tx, id).await? {
        return Ok(());
    }
    for (rank, guess) in (1..).zip(&guesses) {
        repo::insert_guess(&mut *tx, id, rank, guess).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Ghi bệnh thật sau khi ra vườn kiểm tra. Sửa lại được.
pub async fn verify(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: DiseaseInput,
) -> Result<(), AppError> {
    // Bước 1: Kiểm tra tên bệnh
    let disease = match &input.disease {
        Some(name) if name.trim().is_empty() => {
            return Err(AppError::validation("Hãy ghi tên bệnh"));
        }
        Some(name) => name.split_whitespace().collect::<Vec<_>>().join(" "),
        None => String::new(),
    };
    if disease.chars().count() > MAX_DISEASE_CHARS {
        return Err(AppError::validation("Tên bệnh tối đa 60 ký tự"));
    }

    // Bước 2: Lưu và ghi nhật ký chỉnh sửa
    let mut tx = db.begin().await?;
    let before = repo::lock_disease(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    repo::save_disease(&mut *tx, id, &disease, actor.id).await?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "verify",
            entity: ENTITY,
            entity_id: id,
            before: Some(serde_json::json!({ "disease": before })),
            after: Some(serde_json::json!({ "disease": disease })),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Trả về mã ảnh vừa lưu, `None` khi máy người dùng gửi lại ảnh đã có.
pub async fn create(
    db: &PgPool,
    actor: &CurrentUser,
    input: DiagnosisInput,
) -> Result<Option<Uuid>, AppError> {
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
        return Ok(None);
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
    Ok(Some(id))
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

/// AI đúng khi bệnh nêu đầu tiên trùng bệnh thật.
fn is_right(guesses: &[Guess], disease: &str) -> Option<bool> {
    let first = guesses.first()?;
    (!disease.is_empty()).then(|| first.disease.to_lowercase() == disease.to_lowercase())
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
