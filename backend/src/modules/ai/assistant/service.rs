use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::PgPool;

use super::{
    client::{GeminiClient, Media, Question},
    model::{
        AssistantOptions, BillInput, BillItemInput, Draft, DraftInput, LabelDraft, LabelInput,
        SupplyOption,
    },
    prompt,
    read::{read_draft, read_label},
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, FINANCE_EXPENSES, WAREHOUSE_STOCK},
    },
    error::AppError,
    modules::{
        farm::farm_logs,
        finance::expenses::{self, model::ExpenseInput},
        settings::ai_models::{self, model::AiTask},
        warehouse::stock::{
            self,
            model::{ReceiptInput, SupplyInput},
        },
    },
    shared::{
        money_source::PaidFrom,
        photo::{MAX_PHOTO_BYTES, read_jpeg},
    },
};

/// Một phút ghi âm: 16.000 mẫu mỗi giây, mỗi mẫu 2 byte
const MAX_AUDIO_BYTES: usize = 2_000_000;
const MAX_ITEMS: usize = 50;
const UNREADABLE: AppError = AppError::Unavailable("AI trả lời không đọc được, hãy thử lại");

pub async fn options(db: &PgPool, ai: &GeminiClient) -> Result<AssistantOptions, AppError> {
    let supplies = stock::service::list_active(db).await?;
    Ok(AssistantOptions {
        is_enabled: ai.is_enabled(),
        supplies: supplies
            .into_iter()
            .map(|supply| SupplyOption {
                id: supply.id,
                name: supply.name,
                unit: supply.unit,
            })
            .collect(),
    })
}

/// Hy chốt 28/12/2026: AI chỉ điền sẵn, Hy bấm Lưu mới ghi. Hàm này không ghi gì vào database.
pub async fn draft(db: &PgPool, ai: &GeminiClient, input: DraftInput) -> Result<Draft, AppError> {
    // Bước 1: Kiểm tra ảnh, ghi âm trước khi tốn tiền gọi AI
    let text = input.text.trim();
    if text.is_empty() && input.audio.is_none() && input.photo.is_none() {
        return Err(AppError::validation("Hãy nói, gõ hoặc chụp ảnh"));
    }
    if text.chars().count() > 1000 {
        return Err(AppError::validation("Nội dung tối đa 1.000 ký tự"));
    }
    let mut media = Vec::new();
    if let Some(photo) = &input.photo {
        read_jpeg(photo, MAX_PHOTO_BYTES)?;
        media.push(Media {
            mime_type: "image/jpeg",
            data: photo,
        });
    }
    if let Some(audio) = &input.audio {
        validate_wav(audio)?;
        media.push(Media {
            mime_type: "audio/wav",
            data: audio,
        });
    }

    // Bước 2: Hỏi AI. Có ảnh thì dùng model đọc hóa đơn
    let task = if input.photo.is_some() {
        AiTask::Bill
    } else {
        AiTask::Voice
    };
    let model = ai_models::service::model_for(db, task).await?;
    let options = farm_logs::service::options(db).await?;
    let today = farm_logs::service::today(db).await?;
    let answer = ai
        .ask(Question {
            model: &model,
            instruction: prompt::DRAFT,
            text: &prompt::context(today, &options, text),
            media,
            schema: prompt::draft_schema(),
        })
        .await?;

    // Bước 3: Đổi thành bản nháp
    read_draft(answer, &options).ok_or(UNREADABLE)
}

/// Đọc nhãn thuốc. Nhóm IRAC, FRAC thì màn hình tra trong bảng `moa_ingredients`.
pub async fn label(
    db: &PgPool,
    ai: &GeminiClient,
    input: LabelInput,
) -> Result<LabelDraft, AppError> {
    read_jpeg(&input.photo, MAX_PHOTO_BYTES)?;
    let model = ai_models::service::model_for(db, AiTask::Label).await?;
    let answer = ai
        .ask(Question {
            model: &model,
            instruction: prompt::LABEL,
            text: "Đọc nhãn này.",
            media: vec![Media {
                mime_type: "image/jpeg",
                data: &input.photo,
            }],
            schema: prompt::label_schema(),
        })
        .await?;
    read_label(answer).ok_or(UNREADABLE)
}

/// Hy chốt 28/12/2026: phân, thuốc thành phiếu nhập Kho có giá, đồ khác vào Chi phí khác.
/// Lưu cả hóa đơn trong một lần: một dòng lỗi thì không ghi dòng nào. Gửi lại thì không ghi thêm.
pub async fn save_bill(db: &PgPool, actor: &CurrentUser, input: BillInput) -> Result<(), AppError> {
    // Bước 1: Kiểm tra quyền từng phần
    if input.items.is_empty() || input.items.len() > MAX_ITEMS {
        return Err(AppError::validation("Mỗi hóa đơn từ 1 đến 50 dòng"));
    }
    let is_stock = |item: &BillItemInput| matches!(item, BillItemInput::Stock { .. });
    if input.items.iter().any(is_stock) && !can_create(actor, WAREHOUSE_STOCK.code) {
        return Err(AppError::Forbidden("Bạn không có quyền nhập kho"));
    }
    if !input.items.iter().all(is_stock) && !can_create(actor, FINANCE_EXPENSES.code) {
        return Err(AppError::Forbidden("Bạn không có quyền ghi chi phí"));
    }

    // Bước 2: Ghi từng dòng
    let mut tx = db.begin().await?;
    for item in input.items {
        match item {
            BillItemInput::Expense {
                request_id,
                name,
                amount,
            } => {
                let expense = ExpenseInput {
                    request_id,
                    spent_on: input.bought_on,
                    amount,
                    note: name,
                    paid_from: PaidFrom::default(),
                    payer: String::new(),
                };
                expenses::service::create_in(&mut tx, actor, expense, None).await?;
            }
            BillItemInput::Stock {
                request_id,
                supply_id,
                name,
                category,
                unit,
                quantity,
                unit_price,
            } => {
                let supply_id = match supply_id {
                    Some(id) => id,
                    None => {
                        let supply = SupplyInput {
                            name,
                            category,
                            unit,
                            is_active: true,
                            ..SupplyInput::default()
                        };
                        stock::service::find_or_create_in(&mut tx, actor, supply).await?
                    }
                };
                let receipt = ReceiptInput {
                    request_id,
                    supply_id,
                    quantity,
                    unit_price,
                    moved_on: input.bought_on,
                    note: String::new(),
                    paid_from: PaidFrom::default(),
                    payer: String::new(),
                    credit: None,
                };
                stock::service::receive_in(&mut tx, actor, receipt).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}

fn can_create(actor: &CurrentUser, screen: &str) -> bool {
    actor.permissions.allows(screen, Action::Create)
}

fn validate_wav(audio: &str) -> Result<(), AppError> {
    let bytes = STANDARD
        .decode(audio)
        .ok()
        .filter(|bytes| bytes.starts_with(b"RIFF"))
        .ok_or_else(|| AppError::validation("Không đọc được đoạn ghi âm, hãy nói lại"))?;
    if bytes.len() > MAX_AUDIO_BYTES {
        return Err(AppError::validation("Mỗi lần nói tối đa 1 phút"));
    }
    Ok(())
}
