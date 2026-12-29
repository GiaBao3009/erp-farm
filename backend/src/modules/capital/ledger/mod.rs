mod handler;
mod import;
pub mod model;
mod repo;
mod report;
pub mod service;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, get, post, put},
};

use crate::{
    auth::{
        guard::guard,
        screen::{
            Action::{Create, Delete, Update, View},
            CAPITAL_LEDGER, CAPITAL_PAYABLES, Screen,
        },
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[CAPITAL_LEDGER];
/// Trang Nợ cũng cần tổng nợ và các khoản vay. Handler kiểm thêm quyền Tài chính
const DEBT_SCREENS: &[Screen] = &[CAPITAL_LEDGER, CAPITAL_PAYABLES];

/// Đủ cho file Excel 5 MB, dạng base64
const MAX_IMPORT_BODY: usize = 7_000_000;

/// Sổ thu chi vốn: góp vốn, vay, lãi, đầu tư, tiền gửi, tạm ứng.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/capital/ledger",
            guard(get(handler::list), View, SCREENS).merge(guard(
                post(handler::create),
                Create,
                SCREENS,
            )),
        )
        .route(
            "/api/capital/ledger/summary",
            guard(get(handler::summary), View, DEBT_SCREENS),
        )
        .route(
            "/api/capital/ledger/loans",
            guard(get(handler::loans), View, DEBT_SCREENS),
        )
        .route(
            "/api/capital/ledger/month",
            guard(get(handler::month), View, SCREENS),
        )
        .route(
            "/api/capital/ledger/export",
            guard(get(handler::export), View, SCREENS),
        )
        .route(
            "/api/capital/ledger/import",
            guard(post(handler::save_import), Create, SCREENS)
                .layer(DefaultBodyLimit::max(MAX_IMPORT_BODY)),
        )
        .route(
            "/api/capital/ledger/import/preview",
            guard(post(handler::preview_import), Create, SCREENS)
                .layer(DefaultBodyLimit::max(MAX_IMPORT_BODY)),
        )
        .route(
            "/api/capital/ledger/{id}",
            guard(get(handler::get_by_id), View, SCREENS)
                .merge(guard(put(handler::update), Update, SCREENS))
                .merge(guard(delete(handler::remove), Delete, SCREENS)),
        )
}
