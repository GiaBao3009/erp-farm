//! File Excel tổng hợp một tháng: Tổng kết, Thu chi vốn, Góp vốn, Nợ vay, và các trang Chi phí
//! mà người bấm được xem.

use std::borrow::Cow;

use chrono::{Datelike, NaiveDate};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use rust_xlsxwriter::{
    ExcelDateTime, Format, FormatAlign, FormatBorder, Workbook, Worksheet, XlsxError,
};
use sqlx::PgPool;

use super::{
    model::{CapitalEntry, CapitalKind, CapitalSummary, KindTotal, Member, MonthFlow},
    repo, service,
};
use crate::{
    auth::{
        model::CurrentUser,
        screen::{
            Action, FINANCE_EXPENSES, FINANCE_LABOR_COSTS, FINANCE_SUPPLY_COSTS, LABOR_SALARIES,
            Screen,
        },
    },
    error::AppError,
    modules::{
        finance::expenses::{
            self,
            model::{Expense, ExpenseSummary},
        },
        labor::work_orders::{self, model::LaborReport},
        warehouse::stock::{self, model::SupplyReport},
    },
    shared::{money_source::PaidFrom, period::Period},
};

/// Số liệu của file. Trang nào trống là người bấm không được xem.
struct Report {
    period: Period,
    flow: MonthFlow,
    summary: CapitalSummary,
    entries: Vec<CapitalEntry>,
    month_members: Vec<Member>,
    costs: Option<ExpenseSummary>,
    expenses: Option<Vec<Expense>>,
    supplies: Option<SupplyReport>,
    labor: Option<LaborReport>,
}

pub async fn build(db: &PgPool, actor: &CurrentUser, period: Period) -> Result<Vec<u8>, AppError> {
    let period = period.validate()?;
    let can_view = |screen: Screen| actor.permissions.allows(screen.code, Action::View);

    // Bước 1: Lấy số liệu. Nợ và vốn góp tính tới hết tháng của file, không phải tới hôm nay
    let expenses = if can_view(FINANCE_EXPENSES) {
        Some(expenses::service::list_all(db, period).await?)
    } else {
        None
    };
    // Bảng chia phần có dòng Lương, và trừ ngược ra cũng thấy lương, nên cần cả quyền Lương
    let costs = if can_view(FINANCE_EXPENSES) && can_view(LABOR_SALARIES) {
        Some(expenses::service::summary(db, actor, period).await?)
    } else {
        None
    };
    let supplies = if can_view(FINANCE_SUPPLY_COSTS) {
        Some(stock::service::supply_report(db, period).await?)
    } else {
        None
    };
    let labor = if can_view(FINANCE_LABOR_COSTS) {
        Some(work_orders::service::labor_report(db, period).await?)
    } else {
        None
    };
    let report = Report {
        period,
        flow: service::month(db, period).await?,
        summary: service::summary_until(db, period.to).await?,
        entries: repo::list_in_period(db, period).await?,
        month_members: repo::list_members(db, period).await?,
        costs,
        expenses,
        supplies,
        labor,
    };

    // Bước 2: Ghi ra file
    write(&report).map_err(|error| AppError::Internal(format!("Tạo file Excel: {error}")))
}

fn write(report: &Report) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    write_overview(workbook.add_worksheet(), report)?;
    write_entries(workbook.add_worksheet(), &report.entries)?;
    write_members(workbook.add_worksheet(), report)?;
    write_lenders(workbook.add_worksheet(), &report.summary)?;
    if let Some(expenses) = &report.expenses {
        write_expenses(workbook.add_worksheet(), expenses)?;
    }
    if let Some(supplies) = &report.supplies {
        write_supplies(workbook.add_worksheet(), supplies)?;
    }
    if let Some(labor) = &report.labor {
        write_labor(workbook.add_worksheet(), labor)?;
    }
    workbook.save_to_buffer()
}

/// Ghi từng dòng từ trên xuống, giữ kiểu chữ giống nhau ở mọi trang.
struct Sheet<'a> {
    sheet: &'a mut Worksheet,
    row: u32,
}

/// Một ô của bảng.
enum Cell<'a> {
    Text(&'a str),
    Money(Decimal),
    Number(Decimal),
    Date(NaiveDate),
}

impl<'a> Sheet<'a> {
    fn new(
        sheet: &'a mut Worksheet,
        name: &str,
        title: &str,
        widths: &[f64],
    ) -> Result<Self, XlsxError> {
        sheet.set_name(name)?;
        for (column, width) in (0..).zip(widths) {
            sheet.set_column_width(column, *width)?;
        }
        // In ra vừa bề ngang một tờ A4
        sheet.set_paper_size(9).set_print_fit_to_pages(1, 0);
        let format = Format::new()
            .set_bold()
            .set_font_size(16)
            .set_font_color("#17652C");
        sheet.write_with_format(0, 0, title, &format)?;
        Ok(Self { sheet, row: 2 })
    }

    fn section(&mut self, title: &str) -> Result<(), XlsxError> {
        if self.row > 2 {
            self.row += 1;
        }
        let format = Format::new().set_bold().set_font_size(13);
        self.sheet.write_with_format(self.row, 0, title, &format)?;
        self.row += 1;
        Ok(())
    }

    fn header(&mut self, names: &[&str]) -> Result<(), XlsxError> {
        let format = Format::new()
            .set_bold()
            .set_background_color("#E3F3E6")
            .set_border(FormatBorder::Thin)
            .set_border_color("#C9D3CB")
            .set_text_wrap()
            .set_align(FormatAlign::VerticalCenter);
        for (column, name) in (0..).zip(names) {
            self.sheet
                .write_with_format(self.row, column, *name, &format)?;
        }
        self.row += 1;
        Ok(())
    }

    fn line(&mut self, cells: &[Cell], is_total: bool) -> Result<(), XlsxError> {
        let mut base = Format::new()
            .set_border(FormatBorder::Thin)
            .set_border_color("#C9D3CB")
            .set_align(FormatAlign::Top);
        if is_total {
            base = base.set_bold().set_background_color("#F4F6F5");
        }
        for (column, cell) in (0..).zip(cells) {
            match cell {
                Cell::Text(text) => {
                    let format = base.clone().set_text_wrap();
                    self.sheet
                        .write_string_with_format(self.row, column, *text, &format)?;
                }
                Cell::Money(amount) => {
                    let format = base.clone().set_num_format("#,##0");
                    self.sheet
                        .write_with_format(self.row, column, to_f64(*amount), &format)?;
                }
                Cell::Number(value) => {
                    let format = base.clone().set_num_format("#,##0.###");
                    self.sheet
                        .write_with_format(self.row, column, to_f64(*value), &format)?;
                }
                Cell::Date(date) => {
                    let format = base.clone().set_num_format("dd/mm/yyyy");
                    // Năm sau 1900 nên luôn đổi được
                    let value = ExcelDateTime::from_ymd(
                        u16::try_from(date.year()).unwrap_or(1900),
                        u8::try_from(date.month()).unwrap_or(1),
                        u8::try_from(date.day()).unwrap_or(1),
                    )?;
                    self.sheet
                        .write_with_format(self.row, column, &value, &format)?;
                }
            }
        }
        self.row += 1;
        Ok(())
    }

    fn note(&mut self, text: &str) -> Result<(), XlsxError> {
        let format = Format::new().set_italic().set_font_color("#525E55");
        self.sheet.write_with_format(self.row, 0, text, &format)?;
        self.row += 1;
        Ok(())
    }
}

/// Excel chỉ có số thực, tiền đồng dưới 9 triệu tỷ thì không mất số lẻ.
fn to_f64(value: Decimal) -> f64 {
    value.to_f64().unwrap_or_default()
}

fn source(paid_from: PaidFrom, payer: &str) -> Cow<'static, str> {
    match paid_from {
        PaidFrom::Cash => "Tiền mặt".into(),
        PaidFrom::Bank => "Ngân hàng".into(),
        PaidFrom::Member => format!("{payer} trả hộ").into(),
        PaidFrom::Credit => "Mua chịu".into(),
    }
}

fn money(totals: &[KindTotal], kind: CapitalKind) -> Decimal {
    totals
        .iter()
        .find(|total| total.kind == kind)
        .map_or(Decimal::ZERO, |total| total.amount)
}

fn write_overview(sheet: &mut Worksheet, report: &Report) -> Result<(), XlsxError> {
    let Report {
        period,
        flow,
        summary,
        ..
    } = report;
    let format = "%d/%m/%Y";
    let title = format!(
        "Tổng kết từ {} đến {}",
        period.from.format(format),
        period.to.format(format)
    );
    let mut page = Sheet::new(sheet, "Tổng kết", &title, &[38.0, 22.0, 24.0])?;

    page.section("Tiền trong quỹ")?;
    page.header(&["", "Số tiền (đồng)"])?;
    for (name, amount, is_total) in [
        ("Đầu kỳ", flow.opening, false),
        ("Tiền vào", flow.income, false),
        ("Tiền ra", flow.spending, false),
        ("Cuối kỳ", flow.closing, true),
    ] {
        page.line(&[Cell::Text(name), Cell::Money(amount)], is_total)?;
    }

    for (title, is_income) in [("Tiền vào", true), ("Tiền ra", false)] {
        page.section(title)?;
        page.header(&["Khoản", "Trong kỳ", "Từ trước tới nay"])?;
        if !is_income {
            page.line(
                &[
                    Cell::Text("Chi phí vườn (menu Chi phí)"),
                    Cell::Money(flow.farm_cost),
                    Cell::Money(summary.farm_cost),
                ],
                false,
            )?;
        }
        for kind in CapitalKind::ALL {
            let (now, all) = (money(&flow.totals, kind), money(&summary.totals, kind));
            if kind.is_income() == is_income && !kind.is_transfer() && !all.is_zero() {
                let cells = [Cell::Text(kind.label()), Cell::Money(now), Cell::Money(all)];
                page.line(&cells, false)?;
            }
        }
    }

    page.section("Tình hình tới cuối kỳ")?;
    page.header(&["", "Số tiền (đồng)"])?;
    for (name, amount) in [
        ("Tiền mặt trong quỹ", summary.cash_left),
        ("Tiền ngân hàng trong quỹ", summary.bank_left),
        ("Nợ gốc còn lại", summary.loan_left),
        ("Còn gửi tiết kiệm", summary.deposit_left),
        ("Còn tạm ứng chưa hoàn", summary.advance_left),
        (
            "Còn nợ người trả hộ bằng tiền túi",
            summary.member_advance_left,
        ),
    ] {
        page.line(&[Cell::Text(name), Cell::Money(amount)], false)?;
    }

    if let Some(costs) = &report.costs {
        page.section("Chi phí vườn trong kỳ")?;
        page.header(&["Phần", "Số tiền (đồng)"])?;
        let salaries = costs
            .salaries
            .as_ref()
            .map_or(Decimal::ZERO, |paid| paid.amount);
        for (name, amount, is_total) in [
            ("Tiền khoán đã trả", costs.labor.amount, false),
            ("Lương đã trả", salaries, false),
            ("Vật tư mua về kho", costs.supplies.amount, false),
            ("Chi phí khác", costs.other_amount, false),
            ("Tổng", costs.total, true),
            (
                "Trong đó vật tư mua chịu, trả tiền sau",
                costs.total - flow.farm_cost,
                false,
            ),
        ] {
            page.line(&[Cell::Text(name), Cell::Money(amount)], is_total)?;
        }
    }
    Ok(())
}

fn write_entries(sheet: &mut Worksheet, entries: &[CapitalEntry]) -> Result<(), XlsxError> {
    let widths = [13.0, 20.0, 28.0, 18.0, 18.0, 22.0, 46.0];
    let mut page = Sheet::new(sheet, "Thu chi vốn", "Thu chi vốn trong kỳ", &widths)?;
    page.header(&[
        "Ngày",
        "Loại",
        "Người, ngân hàng",
        "Tiền vào",
        "Tiền ra",
        "Tiền từ đâu",
        "Ghi chú",
    ])?;
    let (mut income, mut spending) = (Decimal::ZERO, Decimal::ZERO);
    // Rút, nộp tiền giữa hai chỗ không làm quỹ thay đổi nên không ghi vào đây
    for entry in entries.iter().filter(|entry| !entry.kind.is_transfer()) {
        let source = source(entry.paid_from, &entry.payer);
        let is_income = entry.kind.is_income();
        *(if is_income {
            &mut income
        } else {
            &mut spending
        }) += entry.amount;
        let (plus, minus) = if is_income {
            (Cell::Money(entry.amount), Cell::Text(""))
        } else {
            (Cell::Text(""), Cell::Money(entry.amount))
        };
        let cells = [
            Cell::Date(entry.entered_on),
            Cell::Text(entry.kind.label()),
            Cell::Text(&entry.party),
            plus,
            minus,
            Cell::Text(&source),
            Cell::Text(&entry.note),
        ];
        page.line(&cells, false)?;
    }
    let total = [
        Cell::Text("Tổng"),
        Cell::Text(""),
        Cell::Text(""),
        Cell::Money(income),
        Cell::Money(spending),
        Cell::Text(""),
        Cell::Text(""),
    ];
    page.line(&total, true)
}

fn write_members(sheet: &mut Worksheet, report: &Report) -> Result<(), XlsxError> {
    let mut page = Sheet::new(sheet, "Góp vốn", "Góp vốn từng người", &[30.0, 20.0, 22.0])?;
    page.header(&["Người góp", "Trong kỳ", "Từ trước tới nay"])?;
    let (mut now_sum, mut all_sum) = (Decimal::ZERO, Decimal::ZERO);
    for member in &report.summary.members {
        let name = member.name.to_lowercase();
        let now = report
            .month_members
            .iter()
            .find(|other| other.name.to_lowercase() == name)
            .map_or(Decimal::ZERO, |other| other.amount);
        now_sum += now;
        all_sum += member.amount;
        let cells = [
            Cell::Text(&member.name),
            Cell::Money(now),
            Cell::Money(member.amount),
        ];
        page.line(&cells, false)?;
    }
    page.line(
        &[
            Cell::Text("Tổng"),
            Cell::Money(now_sum),
            Cell::Money(all_sum),
        ],
        true,
    )
}

fn write_lenders(sheet: &mut Worksheet, summary: &CapitalSummary) -> Result<(), XlsxError> {
    let widths = [30.0, 20.0, 20.0, 20.0, 20.0];
    let mut page = Sheet::new(sheet, "Nợ vay", "Nợ vay tới cuối kỳ", &widths)?;
    page.header(&[
        "Người, ngân hàng",
        "Đã vay",
        "Đã trả gốc",
        "Còn nợ gốc",
        "Lãi đã trả",
    ])?;
    let mut sums = [Decimal::ZERO; 4];
    for lender in &summary.lenders {
        let row = [lender.borrowed, lender.repaid, lender.left, lender.interest];
        for (sum, amount) in sums.iter_mut().zip(row) {
            *sum += amount;
        }
        let [borrowed, repaid, left, interest] = row.map(Cell::Money);
        page.line(
            &[Cell::Text(&lender.name), borrowed, repaid, left, interest],
            false,
        )?;
    }
    let [borrowed, repaid, left, interest] = sums.map(Cell::Money);
    page.line(
        &[Cell::Text("Tổng"), borrowed, repaid, left, interest],
        true,
    )
}

fn write_expenses(sheet: &mut Worksheet, expenses: &[Expense]) -> Result<(), XlsxError> {
    let widths = [13.0, 60.0, 20.0, 22.0, 24.0];
    let mut page = Sheet::new(sheet, "Chi phí khác", "Chi phí khác trong kỳ", &widths)?;
    page.header(&[
        "Ngày",
        "Mua cái gì",
        "Số tiền (đồng)",
        "Tiền từ đâu",
        "Người ghi",
    ])?;
    for expense in expenses {
        let source = source(expense.paid_from, &expense.payer);
        let cells = [
            Cell::Date(expense.spent_on),
            Cell::Text(&expense.note),
            Cell::Money(expense.amount),
            Cell::Text(&source),
            Cell::Text(&expense.created_by_name),
        ];
        page.line(&cells, false)?;
    }
    let total = expenses.iter().map(|expense| expense.amount).sum();
    let cells = [
        Cell::Text("Tổng"),
        Cell::Text(""),
        Cell::Money(total),
        Cell::Text(""),
        Cell::Text(""),
    ];
    page.line(&cells, true)
}

fn write_supplies(sheet: &mut Worksheet, report: &SupplyReport) -> Result<(), XlsxError> {
    const UNPRICED: &str = "Có phiếu chưa ghi giá, tiền đang thiếu";
    let widths = [26.0, 32.0, 14.0, 12.0, 20.0, 38.0];
    let mut page = Sheet::new(sheet, "Vật tư", "Vật tư trong kỳ", &widths)?;

    page.section("Đã mua về kho")?;
    page.header(&[
        "Nhóm",
        "Vật tư",
        "Số lượng",
        "Đơn vị",
        "Số tiền (đồng)",
        "Ghi chú",
    ])?;
    for supply in &report.bought {
        let cells = [
            Cell::Text(supply.category.label()),
            Cell::Text(&supply.name),
            Cell::Number(supply.quantity),
            Cell::Text(&supply.unit),
            Cell::Money(supply.amount),
            Cell::Text(if supply.unpriced_count > 0 {
                UNPRICED
            } else {
                ""
            }),
        ];
        page.line(&cells, false)?;
    }
    supply_total(&mut page, report.bought_amount)?;

    page.section("Đã dùng cho từng đồi")?;
    page.header(&[
        "Đồi",
        "Vật tư",
        "Số lượng",
        "Đơn vị",
        "Số tiền (đồng)",
        "Ghi chú",
    ])?;
    for hill in &report.hills {
        let hill_name = hill.hill_name.as_deref().unwrap_or("Dùng chung cả vườn");
        for supply in &hill.supplies {
            let cells = [
                Cell::Text(hill_name),
                Cell::Text(&supply.name),
                Cell::Number(supply.quantity),
                Cell::Text(&supply.unit),
                Cell::Money(supply.amount),
                Cell::Text(if supply.has_unpriced { UNPRICED } else { "" }),
            ];
            page.line(&cells, false)?;
        }
    }
    supply_total(&mut page, report.used_amount)?;
    page.note("Tiền đã dùng chỉ để xem. Tổng chi phí tính theo tiền mua về kho.")
}

fn supply_total(page: &mut Sheet, amount: Decimal) -> Result<(), XlsxError> {
    let blank = || Cell::Text("");
    let cells = [
        Cell::Text("Tổng"),
        blank(),
        blank(),
        blank(),
        Cell::Money(amount),
        blank(),
    ];
    page.line(&cells, true)
}

fn write_labor(sheet: &mut Worksheet, report: &LaborReport) -> Result<(), XlsxError> {
    let widths = [30.0, 14.0, 20.0, 22.0, 20.0, 22.0];
    let mut page = Sheet::new(sheet, "Nhân công", "Nhân công trong kỳ", &widths)?;
    page.header(&[
        "Thợ",
        "Việc xong",
        "Tiền khoán",
        "Đã trả trong kỳ",
        "Còn nợ (cộng dồn)",
        "Đã ứng việc chưa xong",
    ])?;
    for worker in &report.workers {
        let cells = [
            Cell::Text(&worker.worker_name),
            Cell::Number(worker.done_count.into()),
            Cell::Money(worker.done_amount),
            Cell::Money(worker.paid_amount),
            Cell::Money(worker.unpaid_amount),
            Cell::Money(worker.advance_amount),
        ];
        page.line(&cells, false)?;
    }
    let cells = [
        Cell::Text("Tổng"),
        Cell::Number(report.done_count.into()),
        Cell::Money(report.done_amount),
        Cell::Money(report.paid_amount),
        Cell::Money(report.unpaid_amount),
        Cell::Money(report.advance_amount),
    ];
    page.line(&cells, true)
}
