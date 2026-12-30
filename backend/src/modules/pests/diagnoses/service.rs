use std::collections::HashMap;

use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{
        Diagnosis, DiagnosisFilter, DiagnosisInput, DiagnosisState, DiseaseInput, Guess,
        MedicineHints, NewDiagnosis, PestSummary, PlotOption, Success, Treatment,
    },
    prompt, repo,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, FARM_FARM_LOGS, WAREHOUSE_STOCK},
    },
    error::AppError,
    modules::{
        ai::assistant::client::{GeminiClient, Media, Question},
        farm::farm_logs,
        settings::ai_models::{self, model::AiTask},
        warehouse::stock,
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
const HEALTHY: &str = "Cây khỏe";
/// Số lần xử lý có kết quả gửi cho Thư viện, mỗi dòng kèm một ảnh nhỏ
const MAX_SUCCESSES: i64 = 100;
const MAX_STEPS: usize = 10;
const MAX_STEP_CHARS: usize = 200;
const MAX_NOTE_CHARS: usize = 300;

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
                    hill_id: row.hill_id,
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
                    treatment: row.outcome.map(|outcome| Treatment {
                        outcome,
                        steps: row.treatments,
                        note: row.outcome_note,
                        group: row.medicine_group,
                    }),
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

/// Ghi bệnh thật sau khi ra vườn kiểm tra. Sửa lại được. Đổi sang bệnh khác thì bỏ kết quả xử lý
/// đã ghi, vì kết quả đó là của bệnh cũ.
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
    let before = repo::lock_known(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let is_same = before.disease.to_lowercase() == disease.to_lowercase();
    if before.outcome.is_some() && !is_same {
        repo::clear_outcome(&mut *tx, id).await?;
    }
    repo::save_disease(&mut *tx, id, &disease, actor.id).await?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "verify",
            entity: ENTITY,
            entity_id: id,
            before: Some(serde_json::json!({
                "disease": before.disease,
                "treatment": treatment_of(&before),
            })),
            after: Some(serde_json::json!({ "disease": disease })),
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Ghi kết quả xử lý. Phải rõ bệnh rồi mới ghi. Ghi lại thì thay kết quả cũ.
pub async fn save_outcome(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
    input: Treatment,
) -> Result<(), AppError> {
    // Bước 1: Kiểm tra
    let input = validate_treatment(input)?;

    // Bước 2: Lưu và ghi nhật ký chỉnh sửa
    let mut tx = db.begin().await?;
    let before = repo::lock_known(&mut *tx, id)
        .await?
        .ok_or(AppError::NotFound)?;
    if before.disease.is_empty() || before.disease.to_lowercase() == HEALTHY.to_lowercase() {
        return Err(AppError::validation(
            "Ghi bệnh thật trước rồi mới ghi kết quả xử lý",
        ));
    }
    repo::save_outcome(&mut *tx, id, &input, actor.id).await?;
    audit::record(
        &mut *tx,
        AuditEntry {
            user_id: actor.id,
            action: "outcome",
            entity: ENTITY,
            entity_id: id,
            before: treatment_of(&before)
                .as_ref()
                .map(audit::snapshot)
                .transpose()?
                .flatten(),
            after: audit::snapshot(&input)?,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn successes(db: &PgPool) -> Result<Vec<Success>, AppError> {
    let rows = repo::list_successes(db, MAX_SUCCESSES).await?;
    Ok(rows
        .into_iter()
        .map(|row| Success {
            id: row.id,
            hill_name: row.hill_name,
            sign: row.sign,
            thumbnail: STANDARD.encode(row.thumbnail),
            created_at: row.created_at,
            disease: row.disease,
            treatment: Treatment {
                outcome: row.outcome,
                steps: row.treatments,
                note: row.outcome_note,
                group: row.medicine_group,
            },
        })
        .collect())
}

/// Nhóm thuốc trong Kho chỉ gửi cho người được xem Kho, lần phun trước chỉ gửi cho người được xem
/// Nhật ký canh tác.
pub async fn medicines(
    db: &PgPool,
    actor: &CurrentUser,
    id: Uuid,
) -> Result<MedicineHints, AppError> {
    let plot_id = repo::find_plot(db, id).await?.ok_or(AppError::NotFound)?;
    let can_view = |code| actor.permissions.allows(code, Action::View);
    let in_stock = if can_view(WAREHOUSE_STOCK.code) {
        stock::service::groups_in_stock(db).await?
    } else {
        Vec::new()
    };
    let last_groups = match plot_id {
        Some(plot_id) if can_view(FARM_FARM_LOGS.code) => farm_logs::service::last_sprays(db)
            .await?
            .into_iter()
            .find(|spray| spray.plot_id == plot_id)
            .map(|spray| spray.moa_groups)
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    Ok(MedicineHints {
        in_stock,
        last_groups,
    })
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

fn treatment_of(known: &repo::Known) -> Option<Treatment> {
    known.outcome.map(|outcome| Treatment {
        outcome,
        steps: known.treatments.clone(),
        note: known.outcome_note.clone(),
        group: known.medicine_group.clone(),
    })
}

fn validate_treatment(input: Treatment) -> Result<Treatment, AppError> {
    let steps: Vec<String> = input
        .steps
        .iter()
        .map(|step| step.trim().to_string())
        .filter(|step| !step.is_empty())
        .collect();
    let note = input.note.trim().to_string();
    if steps.is_empty() && note.is_empty() {
        return Err(AppError::validation("Chọn việc đã làm"));
    }
    if steps.len() > MAX_STEPS
        || steps
            .iter()
            .any(|step| step.chars().count() > MAX_STEP_CHARS)
    {
        return Err(AppError::validation("Việc đã làm quá dài"));
    }
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(AppError::validation("Ghi thêm tối đa 300 ký tự"));
    }
    if !is_group(&input.group) {
        return Err(AppError::validation(
            "Chọn nhóm thuốc, hoặc Không dùng thuốc",
        ));
    }
    Ok(Treatment {
        steps,
        note,
        ..input
    })
}

/// `none`, `other`, hoặc mã nhóm như "FRAC 4 + M03". Nhờ vậy tên thuốc không lọt vào Thư viện.
fn is_group(group: &str) -> bool {
    let is_code = |part: &str| {
        let code = part
            .strip_prefix("IRAC ")
            .or_else(|| part.strip_prefix("FRAC "))
            .unwrap_or(part);
        (1..=4).contains(&code.len())
            && code
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    };
    matches!(group, "none" | "other")
        || (group.len() <= 30
            && (group.starts_with("IRAC ") || group.starts_with("FRAC "))
            && group.split(" + ").all(is_code))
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
