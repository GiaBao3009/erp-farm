use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::{
    Accounts, BookFilter, BookLine, CapitalEntry, CapitalInput, CapitalKind, Direction, KindTotal,
    Lender, Loan, Member, MoveCount,
};
use crate::shared::{money_source::PaidFrom, period::Period};

pub async fn today(db: impl PgExecutor<'_>) -> sqlx::Result<NaiveDate> {
    sqlx::query_scalar!(r#"SELECT (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS "today!""#)
        .fetch_one(db)
        .await
}

/// Người xem có thấy từng người thợ, từng người lãnh lương không.
#[derive(Debug, Clone, Copy)]
pub struct BookAccess {
    pub labor: bool,
    pub salaries: bool,
}

/// Mọi lần tiền vào, tiền ra trong kỳ, mới đứng trước. Nguồn giống view `money_moves`.
/// Không được xem tiền khoán thì gộp theo ngày, không được xem lương thì gộp theo tháng.
/// Trả hộ bằng tiền túi và chuyển chỗ giữ tiền không làm quỹ đổi nên không vào tổng ngày.
pub async fn list_book(
    db: impl PgExecutor<'_>,
    period: Period,
    filter: &BookFilter,
    access: BookAccess,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<BookLine>> {
    sqlx::query_as!(
        BookLine,
        r#"WITH lines AS (
               SELECT id, kind, entered_on AS moved_on, amount, party, note, paid_from, payer,
                      CASE WHEN kind IN ('cash_withdrawal', 'cash_deposit') THEN 'transfer'
                           WHEN kind IN ('contribution', 'loan', 'other_income',
                                         'deposit_interest', 'deposit_withdrawal',
                                         'advance_return', 'member_advance') THEN 'income'
                           ELSE 'spending' END AS direction
               FROM capital_entries
               WHERE entered_on BETWEEN $1 AND $2
               UNION ALL
               SELECT id, 'expense', spent_on, amount, '', note, paid_from, payer, 'spending'
               FROM expenses
               WHERE spent_on BETWEEN $1 AND $2
               UNION ALL
               SELECT m.id, 'supply', m.moved_on, ROUND(m.quantity * m.unit_price), s.name, m.note,
                      m.paid_from, m.payer, 'spending'
               FROM stock_movements m
               JOIN supplies s ON s.id = m.supply_id
               WHERE m.kind = 'receipt' AND m.paid_from <> 'credit' AND m.unit_price IS NOT NULL
                 AND m.moved_on BETWEEN $1 AND $2
                 AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id)
               UNION ALL
               SELECT MIN(l.work_order_id::text)::uuid, 'labor', l.paid_on, SUM(l.amount),
                      COALESCE(MIN(l.worker), ''), COALESCE(MIN(l.task), ''),
                      l.paid_from, l.payer, 'spending'
               FROM (
                   SELECT p.paid_on, p.amount, p.paid_from, p.payer,
                          CASE WHEN $5 THEN p.id END AS line_id,
                          CASE WHEN $5 THEN p.work_order_id END AS work_order_id,
                          CASE WHEN $5 THEN w.name END AS worker,
                          CASE WHEN $5 THEN o.task_name END AS task
                   FROM work_order_payments p
                   JOIN work_orders o ON o.id = p.work_order_id
                   JOIN workers w ON w.id = o.worker_id
                   WHERE p.paid_on BETWEEN $1 AND $2
               ) l
               GROUP BY l.line_id, l.paid_on, l.paid_from, l.payer
               UNION ALL
               SELECT MIN(l.line_id::text)::uuid, 'salary', MAX(l.paid_on), SUM(l.amount),
                      COALESCE(MIN(l.name), ''), '', l.paid_from, l.payer, 'spending'
               FROM (
                   SELECT p.paid_on, p.amount, p.paid_from, p.payer,
                          CASE WHEN $6 THEN p.id END AS line_id,
                          CASE WHEN $6 THEN s.name END AS name
                   FROM staff_payments p
                   JOIN staff s ON s.id = p.staff_id
                   WHERE p.paid_on BETWEEN $1 AND $2
               ) l
               GROUP BY l.line_id, date_trunc('month', l.paid_on), l.paid_from, l.payer
           )
           SELECT id, kind AS "kind!", direction AS "direction!: Direction",
                  moved_on AS "moved_on!", amount AS "amount!", party AS "party!", note AS "note!",
                  paid_from AS "paid_from!: PaidFrom", payer AS "payer!",
                  SUM(CASE WHEN direction = 'transfer' OR paid_from = 'member' THEN 0
                           WHEN direction = 'income' THEN amount
                           ELSE -amount END) OVER (PARTITION BY moved_on) AS "day_total!"
           FROM lines
           WHERE ($3::text IS NULL OR kind = $3) AND ($4::text IS NULL OR direction = $4)
           ORDER BY moved_on DESC, id DESC NULLS LAST, kind, paid_from, payer
           LIMIT $7 OFFSET $8"#,
        period.from,
        period.to,
        filter.kind,
        filter.direction as Option<Direction>,
        access.labor,
        access.salaries,
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

/// Mọi khoản trong kỳ, cũ đứng trước. Dùng cho file Excel.
pub async fn list_in_period(
    db: impl PgExecutor<'_>,
    period: Period,
) -> sqlx::Result<Vec<CapitalEntry>> {
    sqlx::query_as!(
        CapitalEntry,
        r#"SELECT id, kind AS "kind: CapitalKind", entered_on, amount, party, note,
                  paid_from AS "paid_from: PaidFrom", payer, due_on, annual_rate, loan_id,
                  payable_id IS NOT NULL AS "is_payable_payment!"
           FROM capital_entries
           WHERE entered_on BETWEEN $1 AND $2
           ORDER BY entered_on, id"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

pub async fn totals(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Vec<KindTotal>> {
    sqlx::query_as!(
        KindTotal,
        r#"SELECT kind AS "kind: CapitalKind", SUM(amount) AS "amount!"
           FROM capital_entries
           WHERE entered_on BETWEEN $1 AND $2
           GROUP BY kind"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

/// Người góp nhiều đứng trước. Tên viết hoa thường khác nhau vẫn là một người.
pub async fn list_members(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Vec<Member>> {
    sqlx::query_as!(
        Member,
        r#"SELECT MIN(party) AS "name!", SUM(amount) AS "amount!"
           FROM capital_entries
           WHERE kind = 'contribution' AND entered_on BETWEEN $1 AND $2
           GROUP BY lower(party)
           ORDER BY SUM(amount) DESC, lower(party)"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

/// Còn nợ nhiều đứng trước.
pub async fn list_lenders(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Vec<Lender>> {
    sqlx::query_as!(
        Lender,
        r#"WITH sums AS (
               SELECT MIN(party) AS name,
                      COALESCE(SUM(amount) FILTER (WHERE kind = 'loan'), 0) AS borrowed,
                      COALESCE(SUM(amount) FILTER (WHERE kind = 'loan_repayment'), 0) AS repaid,
                      COALESCE(SUM(amount) FILTER (WHERE kind = 'loan_interest'), 0) AS interest
               FROM capital_entries
               WHERE kind IN ('loan', 'loan_repayment', 'loan_interest')
                 AND entered_on BETWEEN $1 AND $2
               GROUP BY lower(party)
           )
           SELECT name AS "name!", borrowed AS "borrowed!", repaid AS "repaid!",
                  borrowed - repaid AS "left!", interest AS "interest!"
           FROM sums
           ORDER BY borrowed - repaid DESC, borrowed DESC, lower(name)"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

/// Trả về `None` khi `request_id` đã được ghi trước đó.
pub async fn insert(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &CapitalInput,
    payable_id: Option<Uuid>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar!(
        "INSERT INTO capital_entries
             (request_id, kind, entered_on, amount, party, note, created_by, paid_from, payer,
              due_on, annual_rate, loan_id, payable_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         ON CONFLICT (request_id) DO NOTHING
         RETURNING id",
        input.request_id,
        input.kind as CapitalKind,
        input.entered_on,
        input.amount,
        input.party,
        input.note,
        created_by,
        input.paid_from as PaidFrom,
        input.payer,
        input.due_on,
        input.annual_rate,
        input.loan_id,
        payable_id
    )
    .fetch_optional(db)
    .await
}

/// Lần gửi trước với cùng mã có đúng nội dung này không.
pub async fn is_saved(
    db: impl PgExecutor<'_>,
    created_by: Uuid,
    input: &CapitalInput,
) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM capital_entries
               WHERE request_id = $1 AND kind = $2 AND entered_on = $3 AND amount = $4
                 AND party = $5 AND note = $6 AND created_by = $7 AND paid_from = $8
                 AND payer = $9 AND due_on IS NOT DISTINCT FROM $10
                 AND annual_rate IS NOT DISTINCT FROM $11 AND loan_id IS NOT DISTINCT FROM $12
           ) AS "exists!""#,
        input.request_id,
        input.kind as CapitalKind,
        input.entered_on,
        input.amount,
        input.party,
        input.note,
        created_by,
        input.paid_from as PaidFrom,
        input.payer,
        input.due_on,
        input.annual_rate,
        input.loan_id
    )
    .fetch_one(db)
    .await
}

pub async fn delete(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<CapitalInput>> {
    sqlx::query_as!(
        CapitalInput,
        r#"DELETE FROM capital_entries WHERE id = $1
           RETURNING request_id, kind AS "kind: CapitalKind", entered_on, amount, party, note,
                     paid_from AS "paid_from: PaidFrom", payer, due_on, annual_rate, loan_id"#,
        id
    )
    .fetch_optional(db)
    .await
}

/// Khóa dòng để hai người không cùng sửa. Trả về khoản cũ và khoản còn phải trả nối với nó.
pub async fn lock(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> sqlx::Result<Option<(CapitalInput, Option<Uuid>)>> {
    let row = sqlx::query!(
        r#"SELECT request_id, kind AS "kind: CapitalKind", entered_on, amount, party, note,
                  paid_from AS "paid_from: PaidFrom", payer, due_on, annual_rate, loan_id,
                  payable_id
           FROM capital_entries WHERE id = $1 FOR UPDATE"#,
        id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|row| {
        let entry = CapitalInput {
            request_id: row.request_id,
            kind: row.kind,
            entered_on: row.entered_on,
            amount: row.amount,
            party: row.party,
            note: row.note,
            paid_from: row.paid_from,
            payer: row.payer,
            due_on: row.due_on,
            annual_rate: row.annual_rate,
            loan_id: row.loan_id,
        };
        (entry, row.payable_id)
    }))
}

pub async fn update(db: impl PgExecutor<'_>, id: Uuid, input: &CapitalInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE capital_entries
         SET kind = $2, entered_on = $3, amount = $4, party = $5, note = $6, paid_from = $7,
             payer = $8, due_on = $9, annual_rate = $10, loan_id = $11
         WHERE id = $1",
        id,
        input.kind as CapitalKind,
        input.entered_on,
        input.amount,
        input.party,
        input.note,
        input.paid_from as PaidFrom,
        input.payer,
        input.due_on,
        input.annual_rate,
        input.loan_id
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn has_repayments(db: impl PgExecutor<'_>, loan_id: Uuid) -> sqlx::Result<bool> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM capital_entries WHERE loan_id = $1) AS "exists!""#,
        loan_id
    )
    .fetch_one(db)
    .await
}

/// Mọi khoản vay, khoản chưa trả xong và sắp tới hạn đứng trước.
pub async fn list_loans(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<Loan>> {
    sqlx::query_as!(
        Loan,
        r#"SELECT l.id, l.party, l.entered_on, l.amount, l.note, l.due_on, l.annual_rate,
                  r.repaid AS "repaid!", l.amount - r.repaid AS "left!",
                  l.due_on - (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS days_left
           FROM capital_entries l
           CROSS JOIN LATERAL (
               SELECT COALESCE(SUM(p.amount), 0) AS repaid
               FROM capital_entries p WHERE p.loan_id = l.id
           ) r
           WHERE l.kind = 'loan'
           ORDER BY l.amount <= r.repaid, l.due_on NULLS LAST, l.entered_on DESC, l.id"#
    )
    .fetch_all(db)
    .await
}

/// Tiền mặt, tiền ngân hàng còn lại sau khi cộng mọi lần vào, ra trong khoảng ngày.
pub async fn accounts(db: impl PgExecutor<'_>, period: Period) -> sqlx::Result<Accounts> {
    sqlx::query_as!(
        Accounts,
        r#"SELECT COALESCE(SUM(amount) FILTER (WHERE paid_from = 'cash'), 0) AS "cash!",
                  COALESCE(SUM(amount) FILTER (WHERE paid_from = 'bank'), 0) AS "bank!",
                  COALESCE(-SUM(amount) FILTER (WHERE paid_from = 'member'), 0) AS "by_members!"
           FROM money_moves WHERE moved_on BETWEEN $1 AND $2"#,
        period.from,
        period.to
    )
    .fetch_one(db)
    .await
}

/// Vườn còn nợ từng người trả hộ: trả hộ ở khoản chi + ứng tiền túi - đã trả lại.
pub async fn list_member_debts(
    db: impl PgExecutor<'_>,
    period: Period,
) -> sqlx::Result<Vec<Member>> {
    sqlx::query_as!(
        Member,
        r#"SELECT MIN(name) AS "name!", SUM(amount) AS "amount!"
           FROM (
               SELECT payer AS name, -amount AS amount FROM money_moves
               WHERE paid_from = 'member' AND moved_on BETWEEN $1 AND $2
               UNION ALL
               SELECT party, CASE WHEN kind = 'member_advance' THEN amount ELSE -amount END
               FROM capital_entries
               WHERE kind IN ('member_advance', 'member_advance_return')
                 AND entered_on BETWEEN $1 AND $2
           ) d
           GROUP BY lower(name)
           HAVING SUM(amount) <> 0
           ORDER BY SUM(amount) DESC, lower(MIN(name))"#,
        period.from,
        period.to
    )
    .fetch_all(db)
    .await
}

pub async fn repaid(db: impl PgExecutor<'_>, loan_id: Uuid) -> sqlx::Result<Decimal> {
    sqlx::query_scalar!(
        r#"SELECT COALESCE(SUM(amount), 0) AS "repaid!" FROM capital_entries WHERE loan_id = $1"#,
        loan_id
    )
    .fetch_one(db)
    .await
}

pub async fn list_import_rows(db: impl PgExecutor<'_>, ids: &[Uuid]) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!("SELECT id FROM capital_import_rows WHERE id = ANY($1)", ids)
        .fetch_all(db)
        .await
}

/// Trả về `false` khi dòng này đã nạp rồi.
pub async fn insert_import_row(
    db: impl PgExecutor<'_>,
    id: Uuid,
    created_by: Uuid,
) -> sqlx::Result<bool> {
    let result = sqlx::query!(
        "INSERT INTO capital_import_rows (id, created_by) VALUES ($1, $2)
         ON CONFLICT (id) DO NOTHING",
        id,
        created_by
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Mọi lần tiền vào, ra trong app, gồm cả tiền thợ, lương, vật tư. Để dò dòng Excel ghi trùng.
pub async fn list_move_counts(db: impl PgExecutor<'_>) -> sqlx::Result<Vec<MoveCount>> {
    sqlx::query_as!(
        MoveCount,
        r#"SELECT moved_on AS "moved_on!", ABS(amount) AS "amount!", COUNT(*) AS "count!"
           FROM money_moves GROUP BY moved_on, ABS(amount)"#
    )
    .fetch_all(db)
    .await
}
