---
name: create-fe-module
description: >-
  Use this skill when creating a new Angular FE business module or screen under
  frontend/src/app/app-core/<area>/<module>/<screen>/ so the folder path matches the URL
  and follows this project's module structure (routes, type, service, get-list/process
  screens, module/ for child parts), naming conventions and boundary rules.
---

# Tạo module FE mới

Chuẩn đầy đủ nằm ở `.agents/rules/fe-module-structure.md`. Đọc file đó trước.

## Các bước

1. Xác định mảng (`farm`), module (`farm-logs`) và màn hình đầu tiên (mặc định `get-list`). URL sẽ là `/farm/farm-logs/get-list`. Mảng phải có sẵn, muốn thêm mảng mới thì hỏi user.
2. Từ gốc repo, chạy script (đã `npm install` trong `frontend/`):

   ```powershell
   powershell -ExecutionPolicy Bypass -File .agents/skills/create-fe-module/scripts/new-module.ps1 -Area farm -Module farm-logs
   ```

   Module không có dạng danh sách thì thêm `-Screen main`. Script tạo `farm-logs.routes.ts`, `farm-logs.type.ts`, `farm-logs.service.ts` và `get-list/`, kèm file `.spec.ts`.
3. Đăng ký vào `app-core/farm/farm.routes.ts` theo đoạn script in ra. Thêm `data: { screenCode }` và `canActivate: [screenGuard]` theo mục 3 của rule, thêm module vào `app-core/router.ts`.
4. Viết code theo thứ tự: type → service → màn hình → phần con. Thêm màn hình hoặc phần con bằng CLI, chạy trong `frontend/`:

   ```powershell
   # Màn hình thêm/sửa, sau đó thêm route path: 'process' vào farm-logs.routes.ts
   npx ng generate component app-core/farm/farm-logs/process --selector=app-farm-logs-process
   # Phần con của màn hình
   npx ng generate component app-core/farm/farm-logs/module/get-list-table --selector=app-farm-logs-get-list-table
   ```

5. Chỉ tạo `farm-logs.store.ts` khi có từ 2 màn hình cùng dùng một state.
6. Viết Playwright test (skill `test-playwright`), tài liệu `docx/knowledge/<module>.md`, sơ đồ (skill `archify`).

## Kiểm tra

- Mỗi folder màn hình có route cùng tên, và mở được đúng URL `/<mảng>/<module>/<màn hình>`.
- Không import sang module khác. Lệnh sau phải không ra kết quả nào:
  `Get-ChildItem frontend/src/app/app-core/<mang>/<module> -Recurse -Filter *.ts | Select-String -Pattern "~/app-core/", "from '(\.\./){3,}"`
  Lệnh này không bắt được `../../<module-khac>/` viết trong file màn hình. Màn hình chỉ được đi lên 1 cấp (`../`), phần con trong `module/<ten>/` được đi lên 2 cấp.
- Trong `frontend/`: `npm run build` và `npx ng test --watch=false` pass.
