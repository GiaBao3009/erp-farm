//! Nạp sổ Excel: đọc trang "Sổ thu chi", cho xem trước, rồi mới ghi những dòng được chọn.

use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use calamine::{Data, DataType, Reader, Xlsx};
use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy::MidpointAwayFromZero};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    model::{CapitalInput, CapitalKind, ImportInput, ImportPreview, ImportRow, ImportStatus},
    repo, service,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{Action, FINANCE_EXPENSES},
    },
    error::AppError,
    modules::finance::expenses::{self, model::ExpenseInput},
    shared::money_source::PaidFrom,
};

const SHEET: &str = "Sổ thu chi";
/// Loại này nằm ở menu Chi phí, các loại còn lại nằm ở sổ thu chi vốn.
const FARM_COST: &str = "Chi phí vườn";
/// Dòng tiêu đề nằm trong những dòng đầu của trang.
const HEADER_ROWS: usize = 20;
const MAX_ROWS: usize = 5_000;

enum Entry {
    Capital(CapitalInput),
    FarmCost(ExpenseInput),
}

struct ParsedRow {
    id: Uuid,
    view: ImportRow,
    entry: Option<Entry>,
}

/// Chỉ đọc và đối chiếu, không ghi gì.
pub async fn preview(
    db: &PgPool,
    actor: &CurrentUser,
    input: ImportInput,
) -> Result<ImportPreview, AppError> {
    let rows = read(db, actor, &input.file).await?;
    let mut rows: Vec<ImportRow> = rows.into_iter().map(|row| row.view).collect();
    let saved_count = rows.len();
    rows.retain(|row| row.status != ImportStatus::Saved);
    Ok(ImportPreview {
        saved_count: saved_count - rows.len(),
        rows,
    })
}

/// Ghi những dòng được chọn trong một lần, một dòng lỗi thì không ghi dòng nào.
/// Dòng đã nạp rồi (mất sóng, bấm hai lần) thì bỏ qua.
pub async fn save(db: &PgPool, actor: &CurrentUser, input: ImportInput) -> Result<(), AppError> {
    let chosen: HashSet<usize> = input.rows.iter().copied().collect();
    if chosen.is_empty() {
        return Err(AppError::validation("Chưa chọn dòng nào"));
    }
    let rows = read(db, actor, &input.file).await?;
    let mut tx = db.begin().await?;
    for ParsedRow { id, view, entry } in rows {
        if !chosen.contains(&view.row) {
            continue;
        }
        let at_row = |message: &str| {
            AppError::validation(format!("Dòng {} trong file: {message}", view.row))
        };
        let entry = entry.ok_or_else(|| at_row(&view.message))?;
        if !repo::insert_import_row(&mut *tx, id, actor.id).await? {
            continue;
        }
        let result = match entry {
            Entry::Capital(input) => service::create_in(&mut tx, actor, input, None).await,
            Entry::FarmCost(input) => {
                expenses::service::create_in(&mut tx, actor, input, None).await
            }
        };
        result.map_err(|error| match error {
            AppError::Validation(message) => at_row(&message),
            other => other,
        })?;
    }
    tx.commit().await?;
    Ok(())
}

async fn read(db: &PgPool, actor: &CurrentUser, file: &str) -> Result<Vec<ParsedRow>, AppError> {
    // File có cả Chi phí vườn nên cần đủ hai quyền
    if !actor
        .permissions
        .allows(FINANCE_EXPENSES.code, Action::Create)
    {
        return Err(AppError::Forbidden("Nạp Excel cần cả quyền thêm ở Chi phí"));
    }
    let not_excel = || AppError::validation("File này không phải Excel (.xlsx)");
    let bytes = STANDARD.decode(file).map_err(|_| not_excel())?;
    let today = repo::today(db).await?;
    // Đọc file nặng CPU, chạy riêng để không chặn yêu cầu khác
    let mut rows = tokio::task::spawn_blocking(move || parse(bytes, today))
        .await
        .map_err(|error| AppError::Internal(error.to_string()))??;

    // Dòng đã nạp lần trước
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let saved: HashSet<Uuid> = repo::list_import_rows(db, &ids)
        .await?
        .into_iter()
        .collect();
    let mut moves: HashMap<(NaiveDate, Decimal), i64> = repo::list_move_counts(db)
        .await?
        .into_iter()
        .map(|count| ((count.moved_on, count.amount.normalize()), count.count))
        .collect();
    for row in &mut rows {
        if row.entry.is_some() && saved.contains(&row.id) {
            row.view.status = ImportStatus::Saved;
            // Rút, nộp tiền có hai dòng: một dòng trừ, một dòng cộng
            let is_transfer =
                matches!(&row.entry, Some(Entry::Capital(entry)) if entry.kind.is_transfer());
            if let Some(count) = move_count(&mut moves, &row.view) {
                *count -= if is_transfer { 2 } else { 1 };
            }
        }
    }
    // Cùng ngày, cùng số tiền với một khoản đã ghi thẳng trong app: có thể là ghi trùng
    for row in &mut rows {
        if row.view.status != ImportStatus::New {
            continue;
        }
        if let Some(count) = move_count(&mut moves, &row.view).filter(|count| **count > 0) {
            *count -= 1;
            row.view.status = ImportStatus::Similar;
        }
    }
    Ok(rows)
}

fn move_count<'a>(
    moves: &'a mut HashMap<(NaiveDate, Decimal), i64>,
    row: &ImportRow,
) -> Option<&'a mut i64> {
    moves.get_mut(&(row.entered_on?, row.amount?.normalize()))
}

struct Columns {
    date: usize,
    kind: usize,
    party: usize,
    note: usize,
    amount: usize,
    paid_from: Option<usize>,
    payer: Option<usize>,
    due_on: Option<usize>,
}

/// Tìm cột theo chữ ở dòng tiêu đề, nên đổi thứ tự cột vẫn đọc được.
fn find_columns(row: &[Data]) -> Option<Columns> {
    let find = |name: &str| {
        row.iter()
            .position(|cell| text(Some(cell)).to_lowercase().starts_with(name))
    };
    Some(Columns {
        date: find("ngày")?,
        kind: find("loại")?,
        party: find("người")?,
        note: find("nội dung")?,
        amount: find("số tiền")?,
        paid_from: find("tiền từ đâu"),
        payer: find("ai trả hộ"),
        due_on: find("ngày đáo hạn"),
    })
}

fn text(cell: Option<&Data>) -> String {
    match cell {
        None | Some(Data::Empty | Data::Error(_)) => String::new(),
        Some(cell) => cell.to_string().trim().to_owned(),
    }
}

/// Ô kiểu ngày, hoặc chữ dạng 05/01/2027.
fn date(cell: Option<&Data>) -> Option<NaiveDate> {
    match cell? {
        cell @ (Data::DateTime(_) | Data::DateTimeIso(_)) => cell.as_date(),
        Data::String(text) => NaiveDate::parse_from_str(text.trim(), "%d/%m/%Y").ok(),
        _ => None,
    }
}

/// Ô công thức có thể ra số lẻ: làm tròn tới 1 đồng, từ 0,5 thì lên.
fn amount(cell: Option<&Data>) -> Option<Decimal> {
    let value = match cell? {
        Data::Float(value) => Decimal::try_from(*value).ok()?,
        Data::Int(value) => Decimal::from(*value),
        _ => return None,
    };
    Some(value.round_dp_with_strategy(0, MidpointAwayFromZero))
}

fn parse(bytes: Vec<u8>, today: NaiveDate) -> Result<Vec<ParsedRow>, AppError> {
    let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes))
        .map_err(|_| AppError::validation("File này không phải Excel (.xlsx)"))?;
    let sheet = book
        .worksheet_range(SHEET)
        .map_err(|_| AppError::validation(format!("File không có trang \"{SHEET}\"")))?;
    let first_row = sheet.start().map_or(0, |(row, _)| row as usize);
    let (header, columns) = sheet
        .rows()
        .take(HEADER_ROWS)
        .enumerate()
        .find_map(|(index, row)| Some((index, find_columns(row)?)))
        .ok_or_else(|| {
            AppError::validation(format!(
                "Trang \"{SHEET}\" thiếu cột Ngày, Loại, Người, Nội dung hoặc Số tiền"
            ))
        })?;

    let mut repeats = HashMap::new();
    let mut rows = Vec::new();
    for (index, cells) in sheet.rows().enumerate().skip(header + 1) {
        let optional = |column: Option<usize>| column.and_then(|column| cells.get(column));
        let inputs = [
            Some(columns.date),
            Some(columns.kind),
            Some(columns.party),
            Some(columns.note),
            Some(columns.amount),
        ];
        // Dòng để trống sẵn cho tháng sau
        if inputs
            .into_iter()
            .all(|column| text(optional(column)).is_empty())
        {
            continue;
        }
        if rows.len() == MAX_ROWS {
            return Err(AppError::validation(format!(
                "File quá dài, mỗi lần nạp tối đa {MAX_ROWS} dòng"
            )));
        }
        let mut view = ImportRow {
            row: first_row + index + 1,
            status: ImportStatus::Error,
            message: String::new(),
            entered_on: date(cells.get(columns.date)),
            kind: text(cells.get(columns.kind)),
            party: text(cells.get(columns.party)),
            note: text(cells.get(columns.note)),
            amount: amount(cells.get(columns.amount)),
            paid_from: PaidFrom::Bank,
            payer: text(optional(columns.payer)),
            due_on: date(optional(columns.due_on)),
        };
        let source = text(optional(columns.paid_from));
        let id = row_id(&view, &source, &mut repeats);
        let has_bad_due = view.due_on.is_none() && !text(optional(columns.due_on)).is_empty();
        let entry = if has_bad_due {
            Err(AppError::validation("Ngày đáo hạn chưa đúng"))
        } else {
            to_entry(id, &mut view, &source, today)
        };
        let entry = match entry {
            Ok(entry) => {
                view.status = ImportStatus::New;
                Some(entry)
            }
            Err(error) => {
                view.message = error.to_string();
                None
            }
        };
        rows.push(ParsedRow { id, view, entry });
    }
    if rows.is_empty() {
        return Err(AppError::validation("File chưa có dòng nào"));
    }
    Ok(rows)
}

/// Mã của một dòng, tính từ nội dung. Hai dòng giống hệt nhau thì khác nhau ở lần thứ mấy.
fn row_id(view: &ImportRow, source: &str, repeats: &mut HashMap<String, u32>) -> Uuid {
    let content = format!(
        "{:?}|{}|{}|{}|{:?}|{source}|{}",
        view.entered_on, view.kind, view.party, view.note, view.amount, view.payer
    );
    let repeat = repeats.entry(content.clone()).or_default();
    *repeat += 1;
    let hash = Sha256::digest(format!("capital-import|{content}|{repeat}"));
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&hash[..16]);
    uuid::Builder::from_custom_bytes(bytes).into_uuid()
}

fn to_entry(
    request_id: Uuid,
    view: &mut ImportRow,
    source: &str,
    today: NaiveDate,
) -> Result<Entry, AppError> {
    let entered_on = view
        .entered_on
        .filter(|date| date.year() >= 2000)
        .ok_or_else(|| AppError::validation("Ngày chưa đúng, ví dụ 05/01/2027"))?;
    if entered_on > today {
        return Err(AppError::validation("Ngày này chưa tới"));
    }
    let amount = view
        .amount
        .ok_or_else(|| AppError::validation("Số tiền chưa đúng"))?;
    view.paid_from = match source.to_lowercase().as_str() {
        _ if !view.payer.is_empty() => PaidFrom::Member,
        "" | "ngân hàng" => PaidFrom::Bank,
        "tiền mặt" => PaidFrom::Cash,
        _ => {
            return Err(AppError::validation(
                "Tiền từ đâu thì chọn Ngân hàng hoặc Tiền mặt",
            ));
        }
    };
    if view.kind == FARM_COST {
        if view.due_on.is_some() {
            return Err(AppError::validation("Chỉ khoản vay mới có ngày đáo hạn"));
        }
        let entry = ExpenseInput {
            request_id,
            spent_on: entered_on,
            amount,
            note: view.note.clone(),
            paid_from: view.paid_from,
            payer: view.payer.clone(),
        };
        return expenses::service::validate(entry).map(Entry::FarmCost);
    }
    let kind = CapitalKind::ALL
        .into_iter()
        .chain([CapitalKind::CashWithdrawal, CapitalKind::CashDeposit])
        // Trả tiền mua chịu phải gắn với khoản nợ, chỉ ghi được ở Còn phải trả
        .filter(|kind| *kind != CapitalKind::SupplierPayment)
        .find(|kind| kind.label() == view.kind)
        .ok_or_else(|| AppError::validation("Loại chưa đúng, chọn trong danh sách của file"))?;
    let entry = CapitalInput {
        request_id,
        kind,
        entered_on,
        amount,
        party: view.party.clone(),
        note: view.note.clone(),
        paid_from: view.paid_from,
        payer: view.payer.clone(),
        due_on: view.due_on,
        annual_rate: None,
        loan_id: None,
    };
    service::validate(entry).map(Entry::Capital)
}
