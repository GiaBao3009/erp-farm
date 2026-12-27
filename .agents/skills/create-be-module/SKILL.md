---
name: create-be-module
description: >-
  Use this skill when creating a new Rust backend module under backend/src/modules/<area>/<module>/
  (Axum + SQLx + PostgreSQL) so it follows this project's handler/service/repo/model
  layering, naming conventions, API conventions and test layout.
---

# Tạo module BE mới

Đọc trước `.agents/rules/be-module-structure.md`. Có bảng mới thì đọc thêm `.agents/rules/db-schema.md`.

## Các bước

1. Tạo bảng trước bằng skill `db-migration`. `cargo sqlx prepare` cần bảng có thật mới chạy được.
2. Từ gốc repo, chạy script với tên snake_case: mảng và module trùng tên bên FE (đổi `-` thành `_`), đối tượng số ít.

   ```powershell
   powershell -ExecutionPolicy Bypass -File .agents/skills/create-be-module/scripts/new-module.ps1 -Area labor -Module work_orders -Entity work_order
   ```

   Script tạo 5 file trong `src/modules/labor/work_orders/` và `tests/labor_work_orders.rs`. URL là `/api/labor/work-orders`, có sẵn API danh sách và chi tiết. Code mẫu giả định bảng trùng tên module, có cột `id` và `created_at`.
3. Đăng ký vào `src/modules/<mang>/mod.rs` theo đoạn script in ra. Mảng chưa có thì script tạo luôn `mod.rs` của mảng, và cần đăng ký mảng vào `src/modules/mod.rs`.
4. Thêm mã màn hình vào `src/auth/screen.rs` và `frontend/src/app/shared/screen-code.ts` nếu chưa có. Mọi route phải bọc `guard(...)`.
5. Thêm cột vào `model.rs` và `repo.rs`, rồi viết nghiệp vụ trong `service.rs`. Công thức chưa rõ thì hỏi user.
6. Viết test trong `tests/<mang>_<module>.rs`: thành công, dữ liệu sai, không tìm thấy, không có quyền (403), và rollback nếu có transaction.
7. Chạy `cargo sqlx prepare -- --all-targets` trước khi build hay test, và commit `.sqlx/`.
8. Cập nhật model FE tương ứng và `docx/knowledge/<module>.md`.

## Kiểm tra

Chạy đủ các lệnh ở mục 7 của rule.
