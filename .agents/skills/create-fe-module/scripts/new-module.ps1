param(
  [Parameter(Mandatory = $true)]
  [string]$Area,

  [Parameter(Mandatory = $true)]
  [string]$Module,

  [string]$Screen = "get-list",

  [string]$Root = "frontend"
)

$ErrorActionPreference = 'Stop'

# Bước 1: Kiểm tra đầu vào, chặn ghi đè module đã tồn tại
foreach ($name in @($Area, $Module, $Screen)) {
  if ($name -cnotmatch '^[a-z][a-z0-9]*(-[a-z0-9]+)*$') { throw "'$name' phai la kebab-case chu thuong" }
}
if (-not (Test-Path (Join-Path $Root 'angular.json'))) { throw "Khong tim thay $Root/angular.json" }
$areaDir = Join-Path (Resolve-Path $Root).Path "src/app/app-core/$Area"
if (-not (Test-Path (Join-Path $areaDir "$Area.routes.ts"))) { throw "Mang '$Area' chua co. Muon them mang moi thi hoi user truoc" }
$moduleDir = Join-Path $areaDir $Module
if (Test-Path $moduleDir) { throw "Module '$Module' da ton tai tai $moduleDir" }

# Bước 2: Sinh service và màn hình đầu tiên bằng Angular CLI
Push-Location $Root
try {
  & npx.cmd ng generate service "app-core/$Area/$Module/$Module" --type=service --defaults
  if ($LASTEXITCODE -ne 0) { throw "ng generate service that bai" }
  & npx.cmd ng generate component "app-core/$Area/$Module/$Screen" --selector="app-$Module-$Screen" --defaults
  if ($LASTEXITCODE -ne 0) { throw "ng generate component that bai" }
}
finally {
  Pop-Location
}

# Bước 3: Tạo file type và routes (UTF-8 không BOM)
$modulePascal = -join ($Module -split '-' | ForEach-Object { $_.Substring(0, 1).ToUpper() + $_.Substring(1) })
$screenPascal = -join ($Screen -split '-' | ForEach-Object { $_.Substring(0, 1).ToUpper() + $_.Substring(1) })
$routesName = $modulePascal.Substring(0, 1).ToLower() + $modulePascal.Substring(1) + 'Routes'

$types = @"
// Interface/type cua module $Module, khop voi DTO cua BE
export {};

"@
$routes = @"
import { Routes } from '@angular/router';

export const ${routesName}: Routes = [
  { path: '', pathMatch: 'full', redirectTo: '$Screen' },
  { path: '$Screen', loadComponent: () => import('./$Screen/$Screen').then((m) => m.$screenPascal) },
];

"@
$utf8 = New-Object System.Text.UTF8Encoding $false
[IO.File]::WriteAllText((Join-Path $moduleDir "$Module.type.ts"), $types.Replace("`r`n", "`n"), $utf8)
[IO.File]::WriteAllText((Join-Path $moduleDir "$Module.routes.ts"), $routes.Replace("`r`n", "`n"), $utf8)

# Bước 4: In đoạn cần đăng ký
Write-Output "Da tao $Area/$Module tai $moduleDir"
Write-Output "Them vao app-core/$Area/$Area.routes.ts:"
Write-Output "  { path: '$Module', data: { screenCode: '$Area.$Module' }, canActivate: [screenGuard], loadChildren: () => import('./$Module/$Module.routes').then((m) => m.$routesName) },"
Write-Output "Them '$Area.$Module' vao shared/screen-code.ts, VI.screens, app-core/router.ts va backend/src/auth/screen.rs"
Write-Output "URL: /$Area/$Module/$Screen"
