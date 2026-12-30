//! Kiểm tra câu trả lời của AI. Nguồn, tên đồi, tên việc lấy từ dữ liệu của app, không tin lời AI.
use chrono::{Datelike, NaiveDate, TimeDelta};
use serde::Deserialize;
use serde_json::Value;

use super::{
    model::{Advice, AdviceSource, AdviceState, HillAdvice, OpenWork},
    prompt::{Facts, plot_of},
};
use crate::modules::{
    farm::{farm_logs::model::FarmLogKind, guides::model::HillStage},
    warehouse::stock::model::SupplyCategory,
};

/// Tên việc cùng giới hạn với form giao việc
const MAX_NAME: usize = 100;
const MAX_TEXT: usize = 400;
/// Ngày xa hơn chừng này là AI ghi nhầm
const MAX_DAYS_AHEAD: i64 = 30;
/// Đơn vị đi sau một con số thì coi là liều lượng
const DOSE_UNITS: &[&str] = &[
    "ml", "cc", "g", "gr", "gam", "gram", "kg", "ký", "kí", "lạng", "l", "lít", "lit", "ppm",
    "muỗng", "thìa",
];

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawAdvice {
    asks_history: bool,
    intro: Option<String>,
    hills: Vec<RawHill>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawHill {
    hill: Option<usize>,
    needed: bool,
    guide_task: Option<usize>,
    task_name: Option<String>,
    task_kind: Option<String>,
    why: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
}

/// `None` là câu trả lời không đọc được.
pub fn read(answer: Value, facts: &Facts, banned: &[String], question: &str) -> Option<Advice> {
    let raw: RawAdvice = serde_json::from_value(answer).ok()?;
    let hills = facts
        .guide
        .hills
        .iter()
        .enumerate()
        .filter_map(|(number, hill)| {
            let answer = raw.hills.iter().find(|item| item.hill == Some(number));
            if raw.asks_history {
                // Chỉ hiện những đồi được hỏi
                return answer.map(|answer| read_history(answer, hill, facts, banned));
            }
            Some(read_hill(answer, hill, facts, banned))
        })
        .collect::<Vec<_>>();
    let intro = clean(raw.intro.as_deref(), MAX_TEXT);
    let is_usable =
        is_safe(&intro, banned) && (!raw.asks_history || has_known_dates(&intro, facts));
    let intro = if is_usable { intro } else { String::new() };
    // Hỏi chuyện đã làm mà không có câu nào dùng được thì coi như không đọc được
    if raw.asks_history && hills.is_empty() && intro.is_empty() {
        return None;
    }
    let journal = facts.journal.as_ref();
    Some(Advice {
        question: question.into(),
        intro,
        asked_on: facts.today,
        log_until: journal.and_then(|journal| {
            let works = journal.works.iter().map(|work| work.done_on);
            let last_done = journal.last_done.iter().map(|item| item.done_on);
            works.chain(last_done).max()
        }),
        is_log_hidden: journal.is_none(),
        forecast_until: facts
            .forecast
            .as_ref()
            .and_then(|forecast| forecast.days.last())
            .map(|day| day.date),
        hills,
    })
}

fn empty_advice(hill: &HillStage, facts: &Facts, state: AdviceState) -> HillAdvice {
    let stage = facts
        .guide
        .stages
        .iter()
        .find(|stage| Some(stage.id) == hill.stage_id);
    HillAdvice {
        hill_id: hill.hill_id,
        hill_name: hill.hill_name.clone(),
        stage_name: stage.map(|stage| stage.name.clone()),
        plot_id: plot_of(&facts.farm, &hill.hill_name),
        state,
        task_name: String::new(),
        task_kind: None,
        why: String::new(),
        start_date: None,
        end_date: None,
        source: None,
    }
}

/// Hỏi chuyện đã làm: chỉ có câu trả lời, không có việc để giao.
fn read_history(raw: &RawHill, hill: &HillStage, facts: &Facts, banned: &[String]) -> HillAdvice {
    let mut advice = empty_advice(hill, facts, AdviceState::Unusable);
    let why = clean(raw.why.as_deref(), MAX_TEXT);
    if !why.is_empty() && is_safe(&why, banned) && has_known_dates(&why, facts) {
        advice.state = AdviceState::Answered;
        advice.why = why;
    }
    advice
}

/// AI chỉ được đọc lại ngày máy chủ đã gửi. Câu nào có ngày lạ thì bỏ.
fn has_known_dates(text: &str, facts: &Facts) -> bool {
    let mut known = vec![facts.today];
    known.extend(facts.guide.hills.iter().filter_map(|hill| hill.started_on));
    let progress = facts.guide.progress.iter();
    known.extend(progress.filter_map(|item| item.last_done_on));
    if let Some(journal) = &facts.journal {
        known.extend(journal.works.iter().map(|work| work.done_on));
        known.extend(journal.last_done.iter().map(|item| item.done_on));
        known.extend(journal.quarantines.iter().map(|item| item.until));
        known.extend(facts.farm.last_sprays.iter().map(|spray| spray.done_on));
    }
    if facts.shows_works {
        let works = facts.works.iter();
        known.extend(works.flat_map(|work| [work.start_date, work.end_date]));
    }
    let mut words = text.split(|letter: char| !letter.is_ascii_digit() && !"/-".contains(letter));
    words.all(|word| is_known_date(word, &known))
}

/// Chữ không phải ngày thì cho qua. "05/12", "05/12/2026" và "2026-12-05" là ngày, "12/2026" thì không.
fn is_known_date(word: &str, known: &[NaiveDate]) -> bool {
    let parts: Vec<&str> = word.trim_matches(['/', '-']).split(['/', '-']).collect();
    let numbers: Vec<u32> = parts.iter().filter_map(|part| part.parse().ok()).collect();
    if numbers.len() != parts.len() {
        return true;
    }
    let (day, month, year) = match numbers[..] {
        [year, month, day] if year > 31 => (day, month, Some(year)),
        // "20-20-15" là số trên bao phân, không phải ngày
        [day, month, year] if word.contains('/') || year > 31 => (day, month, Some(year)),
        [day, month] if month <= 12 && word.contains('/') => (day, month, None),
        _ => return true,
    };
    known.iter().any(|date| {
        date.day() == day
            && date.month() == month
            && year.is_none_or(|year| date.year_ce().1 == year || date.year_ce().1 % 100 == year)
    })
}

fn read_hill(
    raw: Option<&RawHill>,
    hill: &HillStage,
    facts: &Facts,
    banned: &[String],
) -> HillAdvice {
    let stage = facts
        .guide
        .stages
        .iter()
        .find(|stage| Some(stage.id) == hill.stage_id);
    let mut advice = empty_advice(hill, facts, AdviceState::NoStage);
    // Bước 1: Đồi chưa chọn giai đoạn thì AI nói gì cũng bỏ
    let Some(stage) = stage else {
        return advice;
    };
    advice.state = AdviceState::Unusable;
    let Some(raw) = raw else {
        return advice;
    };

    // Bước 2: Lý do không được có tên thuốc, liều lượng
    let why = clean(raw.why.as_deref(), MAX_TEXT);
    if !is_safe(&why, banned) {
        return advice;
    }
    if !raw.needed {
        advice.state = AdviceState::Nothing;
        advice.why = why;
        return advice;
    }

    // Bước 3: Chỉ ghi "Theo Cẩm nang" khi việc có thật trong giai đoạn của đồi
    let name = clean(raw.task_name.as_deref(), MAX_NAME);
    let task = facts
        .guide
        .tasks
        .iter()
        .enumerate()
        .filter(|(_, task)| task.stage_id == stage.id)
        .find(|(index, task)| match raw.guide_task {
            Some(number) => number == *index,
            None => task.name.to_lowercase() == name.to_lowercase(),
        })
        .map(|(_, task)| task);
    if let Some(task) = task {
        advice.source = Some(AdviceSource::Guide);
        advice.task_name = task.name.clone();
        advice.task_kind = Some(task.kind);
    } else {
        if name.is_empty() || !is_safe(&name, banned) {
            return advice;
        }
        advice.source = Some(AdviceSource::Ai);
        advice.task_name = name;
        advice.task_kind = raw.task_kind.as_deref().and_then(read_kind);
    }
    advice.state = AdviceState::Todo;
    advice.why = why;

    // Bước 4: Ngày sai thì bỏ trống, form giao việc lấy hôm nay
    let days = facts.today..=facts.today + TimeDelta::days(MAX_DAYS_AHEAD);
    advice.start_date = read_date(raw.start_date.as_deref()).filter(|date| days.contains(date));
    advice.end_date = advice.start_date.and_then(|start| {
        read_date(raw.end_date.as_deref()).filter(|end| *end >= start && days.contains(end))
    });
    advice
}

/// Việc trùng tên đang có người làm ở đồi đó thì không cho giao lần nữa.
pub fn mark_assigned(advice: &mut Advice, works: &[OpenWork]) {
    for hill in &mut advice.hills {
        let is_same = |work: &OpenWork| {
            work.hill_name
                .as_ref()
                .is_none_or(|name| *name == hill.hill_name)
                && work.task_name.to_lowercase() == hill.task_name.to_lowercase()
        };
        if hill.state == AdviceState::Todo && works.iter().any(is_same) {
            hill.state = AdviceState::Assigned;
        }
    }
}

/// Tên thuốc trong Kho và tên hoạt chất, viết thường. Tên chung như "Thuốc rầy" thì không cấm.
pub fn banned_names(facts: &Facts, ingredients: Vec<String>) -> Vec<String> {
    facts
        .farm
        .supplies
        .iter()
        .filter(|supply| supply.category == SupplyCategory::Pesticide)
        .flat_map(|supply| {
            let parts = supply.active_ingredients.split([',', '+', ';']);
            parts.chain([supply.name.as_str()])
        })
        .map(str::to_owned)
        .chain(ingredients)
        .map(|name| name.trim().to_lowercase())
        .filter(|name| name.chars().count() >= 4 && !name.starts_with("thuốc "))
        .collect()
}

fn is_safe(text: &str, banned: &[String]) -> bool {
    let text = text.to_lowercase();
    !has_dose(&text) && !banned.iter().any(|name| text.contains(name.as_str()))
}

/// "2 kg", "20ml", "1,5 lít". Mưa tính bằng mm nên không vướng.
fn has_dose(text: &str) -> bool {
    let words: Vec<&str> = text
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let is_unit = |word: &str| DOSE_UNITS.contains(&word);
    let is_number = |word: &str| word.chars().all(|letter| letter.is_ascii_digit());
    words.iter().any(|word| {
        let unit = word.trim_start_matches(|letter: char| letter.is_ascii_digit());
        unit.len() < word.len() && is_unit(unit)
    }) || words
        .windows(2)
        .any(|pair| is_number(pair[0]) && is_unit(pair[1]))
}

fn clean(text: Option<&str>, max: usize) -> String {
    text.unwrap_or_default().trim().chars().take(max).collect()
}

fn read_kind(kind: &str) -> Option<FarmLogKind> {
    serde_json::from_value(Value::String(kind.into())).ok()
}

fn read_date(date: Option<&str>) -> Option<NaiveDate> {
    date?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_doses_but_not_weather_or_dates() {
        for text in ["pha 20ml", "bón 2 kg một gốc", "1,5 lít nước", "100 g"] {
            assert!(has_dose(text), "{text}");
        }
        for text in [
            "mưa 12 mm ngày 02/01",
            "chia 3 lần",
            "gió 10 km/giờ",
            "đợt lá 2 già",
            "nhóm frac 3",
        ] {
            assert!(!has_dose(text), "{text}");
        }
    }

    #[test]
    fn only_dates_the_server_sent_are_kept() {
        let known = ["2026-12-05".parse().unwrap()];
        for word in [
            "05/12",
            "5/12/2026",
            "5/12/26",
            "2026-12-05",
            "12/2026",
            "3",
            "20-20-15",
            "",
        ] {
            assert!(is_known_date(word, &known), "{word}");
        }
        for word in ["06/12", "05/12/2025", "2026-12-06"] {
            assert!(!is_known_date(word, &known), "{word}");
        }
    }

    #[test]
    fn finds_medicine_names() {
        let banned = ["abamectin".to_string()];
        assert!(!is_safe("Phun Abamectin sáng mai", &banned));
        assert!(is_safe("Phun thuốc trừ rầy nhóm IRAC 4A", &banned));
    }
}
