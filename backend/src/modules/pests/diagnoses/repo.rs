use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    DiagnosisRow, DiagnosisSnapshot, Guess, GuessRow, NewDiagnosis, Outcome, PlotOption, Sample,
    SuccessRow, Treatment,
};

pub async fn list(
    db: impl PgExecutor<'_>,
    days: Option<i32>,
    is_known: Option<bool>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<DiagnosisRow>> {
    sqlx::query_as!(
        DiagnosisRow,
        r#"SELECT d.id, p.name AS "plot_name?", p.hill_id AS "hill_id?", h.name AS "hill_name?", d.note, d.thumbnail,
                  u.full_name AS created_by_name, d.created_at,
                  d.asked_at IS NOT NULL AS "is_asked!", d.sample_count, d.disease, d.is_unsure,
                  v.full_name AS "verified_by_name?", d.verified_at,
                  d.outcome AS "outcome: Outcome", d.treatments, d.outcome_note, d.medicine_group
           FROM pest_diagnoses d
           LEFT JOIN plots p ON p.id = d.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           JOIN users u ON u.id = d.created_by
           LEFT JOIN users v ON v.id = d.verified_by
           WHERE ($1::int IS NULL OR d.created_at >= now() - make_interval(days => $1))
             AND ($4::bool IS NULL OR (d.disease <> '') = $4)
           ORDER BY d.created_at DESC, d.id DESC
           LIMIT $2 OFFSET $3"#,
        days,
        limit,
        offset,
        is_known
    )
    .fetch_all(db)
    .await
}

pub async fn list_plots(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<PlotOption>> {
    sqlx::query_as!(
        PlotOption,
        "SELECT p.id, p.name, h.name AS hill_name
         FROM plots p
         JOIN hills h ON h.id = p.hill_id
         WHERE p.is_active
         ORDER BY h.name, p.name, p.id
         LIMIT 2000"
    )
    .fetch_all(db)
    .await
}

pub async fn find_photo(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Vec<u8>>> {
    sqlx::query_scalar!("SELECT photo FROM pest_diagnoses WHERE id = $1", id)
        .fetch_optional(db)
        .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &NewDiagnosis,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO pest_diagnoses (request_id, plot_id, note, photo, thumbnail, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.plot_id,
        input.note,
        input.photo,
        input.thumbnail,
        created_by
    )
    .fetch_optional(db)
    .await
}

/// Trả về phần chữ của dòng vừa xóa, `None` khi không có dòng này.
pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<DiagnosisSnapshot>> {
    sqlx::query_as!(
        DiagnosisSnapshot,
        "DELETE FROM pest_diagnoses WHERE id = $1 RETURNING plot_id, note, disease, created_at",
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn list_guesses(db: impl PgExecutor<'_>, ids: &[Uuid]) -> sqlx::Result<Vec<GuessRow>> {
    sqlx::query_as!(
        GuessRow,
        "SELECT diagnosis_id, disease, check_text
         FROM pest_guesses
         WHERE diagnosis_id = ANY($1)
         ORDER BY diagnosis_id, rank",
        ids
    )
    .fetch_all(db)
    .await
}

pub async fn has_guesses(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM pest_guesses WHERE diagnosis_id = $1) AS "found!""#,
        id
    )
    .fetch_one(db)
    .await
}

/// Mỗi bệnh lấy ảnh vừa xác nhận gần nhất, tối đa `limit` bệnh.
pub async fn list_samples(
    db: impl PgExecutor<'_>,
    except: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<Sample>> {
    sqlx::query_as!(
        Sample,
        r#"SELECT d.disease, d.photo
           FROM (
               SELECT DISTINCT ON (lower(disease)) id, verified_at
               FROM pest_diagnoses
               WHERE disease <> '' AND id <> $1
               ORDER BY lower(disease), verified_at DESC, id DESC
           ) latest
           JOIN pest_diagnoses d ON d.id = latest.id
           ORDER BY latest.verified_at DESC, d.id DESC
           LIMIT $2"#,
        except,
        limit
    )
    .fetch_all(db)
    .await
}

/// Tên hoạt chất và tên thuốc trong Kho, chữ thường. AI nhắc tới thì bỏ câu đó.
pub async fn list_medicine_names(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar!(
        r#"SELECT name AS "name!" FROM moa_ingredients
           UNION
           SELECT lower(name) FROM supplies
           WHERE category = 'pesticide' AND char_length(name) >= 4"#
    )
    .fetch_all(db)
    .await
}

/// Khóa dòng lại để hai lần hỏi cùng lúc không ghi hai bộ câu trả lời.
pub async fn mark_asked(
    db: impl PgExecutor<'_>,
    id: Uuid,
    sample_count: i32,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "UPDATE pest_diagnoses SET asked_at = now(), sample_count = $2 WHERE id = $1",
        id,
        sample_count
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn insert_guess(
    db: impl PgExecutor<'_>,
    id: Uuid,
    rank: i32,
    guess: &Guess,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO pest_guesses (diagnosis_id, rank, disease, check_text)
         VALUES ($1, $2, $3, $4)",
        id,
        rank,
        guess.disease,
        guess.check
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct Known {
    pub disease: String,
    pub outcome: Option<Outcome>,
    pub treatments: Vec<String>,
    pub outcome_note: String,
    pub medicine_group: String,
}

/// Bệnh thật và kết quả đang ghi, `None` khi không có dòng này.
pub async fn lock_known(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Known>> {
    sqlx::query_as!(
        Known,
        r#"SELECT disease, outcome AS "outcome: Outcome", treatments, outcome_note, medicine_group
           FROM pest_diagnoses
           WHERE id = $1
           FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await
}

pub async fn clear_outcome(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE pest_diagnoses
         SET outcome = NULL, treatments = '{}', outcome_note = '', medicine_group = 'none',
             outcome_by = NULL, outcome_at = NULL
         WHERE id = $1",
        id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn save_outcome(
    db: impl PgExecutor<'_>,
    id: Uuid,
    input: &Treatment,
    outcome_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE pest_diagnoses
         SET outcome = $2, treatments = $3, outcome_note = $4, medicine_group = $5,
             outcome_by = $6, outcome_at = now()
         WHERE id = $1",
        id,
        input.outcome as Outcome,
        &input.steps,
        input.note,
        input.group,
        outcome_by
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Những lần khỏi hoặc có đỡ, mới nhất đứng đầu.
pub async fn list_successes(db: impl PgExecutor<'_>, limit: i64) -> sqlx::Result<Vec<SuccessRow>> {
    sqlx::query_as!(
        SuccessRow,
        r#"SELECT d.id, h.name AS "hill_name?", d.note AS sign, d.thumbnail, d.created_at, d.disease,
                  d.outcome AS "outcome!: Outcome", d.treatments, d.outcome_note, d.medicine_group
           FROM pest_diagnoses d
           LEFT JOIN plots p ON p.id = d.plot_id
           LEFT JOIN hills h ON h.id = p.hill_id
           WHERE d.outcome IN ('cured', 'better')
           ORDER BY d.created_at DESC, d.id DESC
           LIMIT $1"#,
        limit
    )
    .fetch_all(db)
    .await
}

/// `None` là không có ảnh này, `Some(None)` là ảnh chưa ghi đồi.
pub async fn find_plot(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<Option<Uuid>>> {
    sqlx::query_scalar!("SELECT plot_id FROM pest_diagnoses WHERE id = $1", id)
        .fetch_optional(db)
        .await
}

/// `disease` trống là đã xem mà vẫn chưa rõ.
pub async fn save_disease(
    db: impl PgExecutor<'_>,
    id: Uuid,
    disease: &str,
    verified_by: Uuid,
) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE pest_diagnoses
         SET disease = $2, is_unsure = ($2 = ''), verified_by = $3, verified_at = now()
         WHERE id = $1",
        id,
        disease,
        verified_by
    )
    .execute(db)
    .await?;
    Ok(())
}

pub struct Counts {
    pub checked_count: i64,
    pub right_count: i64,
    pub waiting_count: i64,
}

/// Đúng là bệnh AI nêu đầu tiên trùng bệnh thật, không phân biệt hoa thường.
pub async fn count(db: impl PgExecutor<'_>) -> sqlx::Result<Counts> {
    sqlx::query_as!(
        Counts,
        r#"SELECT count(*) FILTER (WHERE d.disease <> '' AND g.disease IS NOT NULL)
                      AS "checked_count!",
                  count(*) FILTER (WHERE d.disease <> '' AND lower(g.disease) = lower(d.disease))
                      AS "right_count!",
                  count(*) FILTER (WHERE d.disease = '') AS "waiting_count!"
           FROM pest_diagnoses d
           LEFT JOIN pest_guesses g ON g.diagnosis_id = d.id AND g.rank = 1"#
    )
    .fetch_one(db)
    .await
}
