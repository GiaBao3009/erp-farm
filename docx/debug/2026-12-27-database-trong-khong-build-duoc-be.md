# Database trống thì backend không build được

**Ngày:** 2026-12-27 · **Mức độ:** trung bình
**Test chặn lỗi:** `backend/tests/build_config.rs`

## Triệu chứng

Máy mới, vừa bật database lần đầu, chạy `cargo run` thì báo 74 lỗi dạng:

```text
error returned from database: relation "users" does not exist
```

## Cách tái hiện

1. Bật database mới, chưa có bảng nào.
2. Trong `backend/`, chạy `cargo run`.

## Nguyên nhân gốc

Lúc build, SQLx thấy `DATABASE_URL` trong `.env` nên hỏi database để kiểm tra câu SQL. Nhưng bảng chỉ được tạo khi app đã chạy, nên database trống thì không bao giờ build xong.

## Cách sửa

Thêm `backend/.cargo/config.toml` đặt `SQLX_OFFLINE = "true"`. Build kiểm tra câu SQL theo `.sqlx/` đã commit. Lệnh `cargo sqlx prepare` vẫn hỏi database thật.

## File liên quan

- `backend/.cargo/config.toml`

## Bài học / phòng tránh

Thêm hoặc sửa câu SQL thì chạy `cargo sqlx prepare -- --all-targets` trước khi build, và commit `.sqlx/`. Đã ghi vào `be-module-structure.md`.
