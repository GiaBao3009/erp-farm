# Khung BE

**Liên quan:** `backend/**`, `docker-compose.yml`, `frontend/proxy.conf.json`, `frontend/src/app/app-core/settings/menu/`
**Cập nhật:** 2026-12-27

## 1. Mục đích

Khung chung cho BE Rust: cấu hình, kết nối PostgreSQL, tự chạy migration, định dạng lỗi, API kiểm tra. Đăng nhập và phân quyền xem [dang-nhap-phan-quyen.md](dang-nhap-phan-quyen.md).

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `.cargo/config.toml` | Bật `SQLX_OFFLINE` để build không cần database có sẵn bảng |
| `src/main.rs` | Đọc `.env`, nối DB, chạy migration còn thiếu, mở cổng |
| `src/lib.rs` | `app(state)`: ghép router. Test gọi thẳng hàm này |
| `src/config.rs` | `DATABASE_URL`, `HOST`, `PORT`, `COOKIE_SECURE`, `ADMIN_PHONE`, `ADMIN_PASSWORD`, `FARM_LATITUDE`, `FARM_LONGITUDE`, `WEATHER_CONTACT`, `ARCGIS_API_KEY` |
| `src/error.rs` | `AppError`, mọi lỗi trả JSON `{ code, message }` |
| `src/health.rs` | `GET /api/health`: server chạy và truy vấn được DB |
| `src/shared/pagination.rs` | `PageQuery` và `Page<T>` (`items`, `hasMore`) cho API danh sách |
| `src/shared/number.rs` | Kiểm tra số dương, số chữ số lẻ |
| `src/modules/mod.rs` | Nơi đăng ký các mảng |
| `docker-compose.yml` (gốc repo) | PostgreSQL 18 cho máy dev, cổng 5433 |

## 3. Luồng hoạt động

**Data flow:** trình duyệt → `localhost:4200/api/...` → proxy của Angular → Rust `127.0.0.1:8080` → PostgreSQL `127.0.0.1:5433`

**UI flow:** Cài đặt → khối "Kết nối máy chủ" hiện đã kết nối hay không, có nút kiểm tra lại.

## 4. Lưu ý cho người sau

- Cổng DB là **5433** vì 5432 trên máy Hy đã có PostgreSQL khác.
- BE tự chạy migration lúc khởi động. Trước khi deploy lên production phải quyết định có giữ cách này không, vì `AGENTS.md` cấm tự chạy migration trên production.
- Deploy thì đặt `HOST=0.0.0.0`, và dùng mật khẩu DB khác.
- DB tắt thì API chờ tối đa 5 giây rồi trả lỗi 500. DB bật lại thì tự kết nối lại, không cần khởi động lại BE.
- `.sqlx/` có một file cho mỗi câu SQL viết trong code, để kiểm tra lúc build mà không cần hỏi database. Sửa câu SQL thì phải chạy lại `cargo sqlx prepare -- --all-targets`. Chạy app bao nhiêu lần cũng không thêm file.
- `cargo test` tạo database tạm cho từng test, không đụng dữ liệu dev.
- `docker compose down` giữ dữ liệu. `docker compose down -v` **xóa sạch** dữ liệu dev.
