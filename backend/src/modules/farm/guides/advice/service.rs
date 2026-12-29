use chrono::{DateTime, Datelike, NaiveDate, TimeDelta, Timelike, Utc, Weekday};
use sqlx::PgPool;

use super::{
    model::{Advice, AdviceOptions, AdviceState, QuestionInput},
    prompt::{self, Facts},
    read, repo,
};
use crate::{
    error::AppError,
    modules::{
        ai::assistant::client::{GeminiClient, Question},
        farm::{farm_logs, guides},
        incidents::reports,
        settings::ai_models::{self, model::AiTask},
        warehouse::stock,
        weather::forecast::client::WeatherClient,
    },
};

const MAX_QUESTION: usize = 300;
/// Đủ để thấy các việc gần đây, không gửi cả sổ
const LOG_LIMIT: i64 = 50;
const INCIDENT_LIMIT: i64 = 50;
const WEEKLY_QUESTION: &str = "Tuần này nên làm gì?";
/// Mỗi sáng thứ Hai, giờ Việt Nam
const WEEKLY_HOUR: u32 = 5;

pub async fn options(db: &PgPool, ai: &GeminiClient) -> Result<AdviceOptions, AppError> {
    let today = farm_logs::service::today(db).await?;
    Ok(AdviceOptions {
        is_enabled: ai.is_enabled(),
        weekly: weekly(db, today).await?,
    })
}

/// Gợi ý tự soạn của tuần này. Việc nào đã giao từ lúc đó thì báo đã giao.
pub async fn weekly(db: &PgPool, today: NaiveDate) -> Result<Option<Advice>, AppError> {
    let Some(mut advice) = repo::find_weekly(db, monday_of(today)).await? else {
        return Ok(None);
    };
    read::mark_assigned(&mut advice, &repo::list_open_works(db).await?);
    Ok(Some(advice))
}

/// Số đồi có việc nên làm trong gợi ý tuần này, để báo ở nút chuông.
pub async fn weekly_count(db: &PgPool, today: NaiveDate) -> Result<usize, AppError> {
    Ok(weekly(db, today).await?.map_or(0, |advice| {
        let is_todo = |state| state == AdviceState::Todo;
        advice
            .hills
            .iter()
            .filter(|hill| is_todo(hill.state))
            .count()
    }))
}

/// Người dùng hỏi. Không lưu câu hỏi và câu trả lời.
pub async fn ask(
    db: &PgPool,
    ai: &GeminiClient,
    weather: &WeatherClient,
    input: QuestionInput,
) -> Result<Advice, AppError> {
    let question = input.question.trim();
    if question.is_empty() {
        return Err(AppError::validation("Gõ câu hỏi, hoặc bấm câu có sẵn"));
    }
    if question.chars().count() > MAX_QUESTION {
        return Err(AppError::validation("Câu hỏi tối đa 300 ký tự"));
    }
    let facts = collect(db, weather).await?;
    if !has_stage(&facts) {
        return Err(AppError::validation(
            "Chọn giai đoạn cho ít nhất một đồi rồi mới hỏi AI",
        ));
    }
    answer(db, ai, &facts, question).await
}

/// Tới sáng thứ Hai mà tuần này chưa có gợi ý thì soạn một bản. Trả về `true` khi vừa soạn.
/// Chưa có khóa, hoặc chưa đồi nào chọn giai đoạn thì bỏ qua, không gọi AI.
pub async fn run_weekly(
    db: &PgPool,
    ai: &GeminiClient,
    weather: &WeatherClient,
    now: DateTime<Utc>,
) -> Result<bool, AppError> {
    // Bước 1: Đúng lúc và chưa có
    let vn_now = now.naive_utc() + TimeDelta::hours(7);
    let today = vn_now.date();
    if !ai.is_enabled() || today.weekday() != Weekday::Mon || vn_now.hour() < WEEKLY_HOUR {
        return Ok(false);
    }
    if repo::find_weekly(db, today).await?.is_some() {
        return Ok(false);
    }

    // Bước 2: Hỏi AI rồi lưu
    let facts = collect(db, weather).await?;
    if !has_stage(&facts) {
        return Ok(false);
    }
    let advice = answer(db, ai, &facts, WEEKLY_QUESTION).await?;
    repo::save_weekly(db, today, &advice).await?;
    Ok(true)
}

async fn collect(db: &PgPool, weather: &WeatherClient) -> Result<Facts, AppError> {
    let today = farm_logs::service::today(db).await?;
    // Không lấy được thời tiết thì vẫn trả lời, câu trả lời ghi rõ là không có dự báo
    let forecast = weather.forecast().await.unwrap_or_default();
    Ok(Facts {
        today,
        guide: guides::service::get(db).await?,
        farm: farm_logs::service::options(db).await?,
        logs: farm_logs::service::timeline(db, LOG_LIMIT).await?,
        quarantines: farm_logs::service::quarantines(db, today).await?,
        incidents: reports::service::list_open(db, INCIDENT_LIMIT).await?,
        works: repo::list_open_works(db).await?,
        forecast,
    })
}

/// Gọi AI đúng một lần cho cả vườn.
async fn answer(
    db: &PgPool,
    ai: &GeminiClient,
    facts: &Facts,
    question: &str,
) -> Result<Advice, AppError> {
    let ingredients = stock::service::moa_ingredients(db).await?;
    let ingredients = ingredients.into_iter().map(|item| item.name).collect();
    let banned = read::banned_names(facts, ingredients);
    let model = ai_models::service::model_for(db, AiTask::Advice).await?;
    let raw = ai
        .ask(Question {
            model: &model,
            instruction: prompt::ADVICE,
            text: &prompt::context(facts, question),
            media: Vec::new(),
            schema: prompt::schema(),
        })
        .await?;
    let mut advice = read::read(raw, facts, &banned, question).ok_or(AppError::Unavailable(
        "AI trả lời không đọc được, hãy thử lại",
    ))?;
    read::mark_assigned(&mut advice, &facts.works);
    Ok(advice)
}

fn has_stage(facts: &Facts) -> bool {
    facts.guide.hills.iter().any(|hill| hill.stage_id.is_some())
}

fn monday_of(date: NaiveDate) -> NaiveDate {
    date - TimeDelta::days(date.weekday().num_days_from_monday().into())
}
