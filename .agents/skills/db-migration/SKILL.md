---
name: db-migration
description: >-
  Use this skill when creating or changing PostgreSQL tables, columns, indexes or constraints
  in this project: writing a SQLx migration in backend/migrations/, applying it to the dev
  database, and refreshing the .sqlx query cache.
---

# Tạo và chạy migration

Đọc trước `.agents/rules/db-schema.md`.

## Cài đặt (lần đầu)

```powershell
cargo install sqlx-cli --no-default-features --features rustls,postgres
```

`backend/.env` cần có `DATABASE_URL=postgres://farm:farm_dev@127.0.0.1:5433/farm_erp`.

## Các bước (chạy trong `backend/`)

1. Kiểm tra `DATABASE_URL` đang trỏ vào DB dev. **Không tự chạy migration trên DB production.**
2. Xem bảng liên quan trong `migrations/` để không tạo trùng.
3. Tạo file: `sqlx migrate add create_stock_receipts`
4. Viết SQL. Có xóa cột/bảng hoặc đổi kiểu dữ liệu thì dừng lại hỏi user.
5. Chạy: `sqlx migrate run`, rồi xem lại bằng `sqlx migrate info`.
6. Sửa `repo.rs`/`model.rs` bị ảnh hưởng, rồi chạy `cargo sqlx prepare -- --all-targets`. Commit `.sqlx/` cùng file migration.
7. Chạy `cargo test`.

## Viết sai migration thì sao

- Chưa ai khác chạy: sửa file rồi `sqlx database reset`. Lệnh này **xóa sạch DB dev**, phải hỏi user trước.
- Đã merge hoặc đã chạy ở nơi khác: thêm migration mới để sửa.
