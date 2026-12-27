param(
  [Parameter(Mandatory = $true)]
  [string]$Area,

  [Parameter(Mandatory = $true)]
  [string]$Module,

  [Parameter(Mandatory = $true)]
  [string]$Entity,

  [string]$Root = "backend"
)

$ErrorActionPreference = 'Stop'

# Bước 1: Kiểm tra đầu vào, chặn ghi đè module đã tồn tại
foreach ($name in @($Area, $Module, $Entity)) {
  if ($name -cnotmatch '^[a-z][a-z0-9]*(_[a-z0-9]+)*$') { throw "'$name' phai la snake_case chu thuong" }
}
if ($Module -eq $Entity) { throw "Module (so nhieu) va Entity (so it) phai khac nhau" }
$cargoPath = Join-Path $Root 'Cargo.toml'
if (-not (Test-Path $cargoPath)) { throw "Khong tim thay $cargoPath" }
$rootDir = (Resolve-Path $Root).Path
$areaMod = Join-Path $rootDir "src/modules/$Area/mod.rs"
$moduleDir = Join-Path $rootDir "src/modules/$Area/$Module"
$testFile = Join-Path $rootDir "tests/${Area}_$Module.rs"
if (Test-Path $moduleDir) { throw "Module '$Module' da ton tai tai $moduleDir" }
if (Test-Path $testFile) { throw "File test da ton tai: $testFile" }

# Bước 2: Chuẩn bị các biến thể tên
$pascal = -join ($Entity -split '_' | ForEach-Object { $_.Substring(0, 1).ToUpper() + $_.Substring(1) })
$url = "/api/$Area/$Module" -replace '_', '-'
$code = "$Area.$Module" -replace '_', '-'
$screen = "${Area}_$Module".ToUpper()

$screenFile = Join-Path $rootDir 'src/auth/screen.rs'
$hasScreen = (Test-Path $screenFile) -and [IO.File]::ReadAllText($screenFile).Contains("`"$code`"")

# Bước 3: Nội dung từng file (__X__ được thay ở bước 4)
$files = @{}
$files["$moduleDir/mod.rs"] = @'
mod handler;
pub mod model;
mod repo;
pub mod service;

use axum::{Router, routing::get};

use crate::{
    auth::{
        guard::guard,
        screen::{Action::View, __SCREEN__, Screen},
    },
    state::AppState,
};

const SCREENS: &[Screen] = &[__SCREEN__];

pub fn router() -> Router<AppState> {
    Router::new()
        .route("__URL__", guard(get(handler::list), View, SCREENS))
        .route(
            "__URL__/{id}",
            guard(get(handler::get_by_id), View, SCREENS),
        )
}
'@
$files["$moduleDir/model.rs"] = @'
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct __PASCAL__ {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
}
'@
$files["$moduleDir/repo.rs"] = @'
use sqlx::PgExecutor;
use uuid::Uuid;

use super::model::__PASCAL__;

pub async fn list(
    db: impl PgExecutor<'_>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<__PASCAL__>> {
    sqlx::query_as!(
        __PASCAL__,
        "SELECT id, created_at FROM __MODULE__ ORDER BY created_at DESC, id DESC LIMIT $1 OFFSET $2",
        limit,
        offset
    )
    .fetch_all(db)
    .await
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: Uuid) -> sqlx::Result<Option<__PASCAL__>> {
    sqlx::query_as!(
        __PASCAL__,
        "SELECT id, created_at FROM __MODULE__ WHERE id = $1",
        id
    )
    .fetch_optional(db)
    .await
}
'@
$files["$moduleDir/service.rs"] = @'
use sqlx::PgPool;
use uuid::Uuid;

use super::{model::__PASCAL__, repo};
use crate::{error::AppError, shared::pagination::PageQuery};

pub async fn list(db: &PgPool, page: &PageQuery) -> Result<Vec<__PASCAL__>, AppError> {
    Ok(repo::list(db, page.limit(), page.offset()).await?)
}

pub async fn get_by_id(db: &PgPool, id: Uuid) -> Result<__PASCAL__, AppError> {
    repo::find_by_id(db, id).await?.ok_or(AppError::NotFound)
}
'@
$files["$moduleDir/handler.rs"] = @'
use axum::{
    Json,
    extract::{Path, Query, State},
};
use uuid::Uuid;

use super::{model::__PASCAL__, service};
use crate::{error::AppError, shared::pagination::PageQuery, state::AppState};

pub async fn list(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Vec<__PASCAL__>>, AppError> {
    Ok(Json(service::list(&state.db, &page).await?))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<__PASCAL__>, AppError> {
    Ok(Json(service::get_by_id(&state.db, id).await?))
}
'@
$files[$testFile] = @'
mod common;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use common::TestApp;

const URL: &str = "__URL__";
const SCREEN: &str = "__CODE__";

#[sqlx::test]
async fn list_returns_ok(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on(SCREEN);

    assert_eq!(app.get(URL, &admin).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn unknown_id_returns_not_found(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await.on(SCREEN);

    let uri = format!("{URL}/00000000-0000-0000-0000-000000000000");
    assert_eq!(app.get(&uri, &admin).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn user_without_permission_is_forbidden(db: PgPool) {
    let app = TestApp::new(db);
    let admin = app.admin().await;
    let staff_id = app.create_user(&admin, "0911111111").await;
    app.create_group(&admin, "Không có quyền", &[&staff_id], json!({})).await;
    let staff = app.caller("0911111111").await.on(SCREEN);

    assert_eq!(app.get(URL, &staff).await.status, StatusCode::FORBIDDEN);
}
'@

# Mảng chưa có thì tạo luôn mod.rs của mảng
$newArea = -not (Test-Path $areaMod)
if ($newArea) {
  $files[$areaMod] = @'
pub mod __MODULE__;

use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new().merge(__MODULE__::router())
}
'@
}

# Bước 4: Ghi file (UTF-8 không BOM, xuống dòng LF)
New-Item -ItemType Directory -Force -Path $moduleDir, (Split-Path $testFile) | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding $false
foreach ($path in $files.Keys) {
  $content = $files[$path].Replace('__PASCAL__', $pascal).Replace('__MODULE__', $Module).Replace('__URL__', $url).Replace('__CODE__', $code).Replace('__SCREEN__', $screen)
  [IO.File]::WriteAllText($path, $content.Replace("`r`n", "`n") + "`n", $utf8)
}

# Bước 5: In đoạn cần đăng ký
Write-Output "Da tao $Area/$Module tai $moduleDir va $testFile"
if ($newArea) {
  Write-Output "Mang moi. Them vao src/modules/mod.rs:"
  Write-Output "  pub mod $Area;"
  Write-Output "  .merge(${Area}::router())   // trong ham router()"
}
else {
  Write-Output "Them vao src/modules/$Area/mod.rs:"
  Write-Output "  pub mod $Module;"
  Write-Output "  .merge(${Module}::router())   // trong ham router()"
}
if (-not $hasScreen) {
  Write-Output "Ma man hinh $code chua co. Them $screen vao src/auth/screen.rs (ca hang va danh sach SCREENS)"
  Write-Output "va them '$code' vao frontend/src/app/shared/screen-code.ts"
}
Write-Output "Sau do chay: cargo fmt"
