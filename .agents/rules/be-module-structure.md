---
trigger: model_decision
description: Chuẩn cấu trúc BE Rust (Axum + SQLx + PostgreSQL), trách nhiệm từng file, boundary, lỗi, transaction, quy ước API và test. Đọc khi tạo, sửa hoặc review code BE.
---

# Chuẩn cấu trúc BE (Rust)

Stack: Axum 0.8, SQLx 0.9 (cần Rust từ 1.94), PostgreSQL 18. Một service duy nhất, bên trong chia theo **mảng → module**, trùng tên với FE.

**Nhìn URL là biết file nằm ở đâu:** `/api/finance/expenses` -> `src/modules/finance/expenses/`. Tên folder Rust dùng `_` thay cho `-`: `/api/labor/work-orders` -> `modules/labor/work_orders/`.

## 1. Cấu trúc thư mục

```text
backend/
├── Cargo.toml / Cargo.lock      # Commit cả hai
├── build.rs                     # Biên dịch lại khi migrations/ đổi
├── .env                         # DATABASE_URL, không commit (có .env.example)
├── .cargo/config.toml          # Bật SQLX_OFFLINE: build đọc .sqlx/, không hỏi DB
├── .sqlx/                       # Cache kiểm tra SQL, sinh bằng cargo sqlx prepare, phải commit
├── migrations/                  # Nơi duy nhất tạo/sửa bảng
├── seeds/                       # Dữ liệu mẫu cho dev
├── tests/                       # Test API với DB thật, mỗi module 1 file: finance_expenses.rs
└── src/
    ├── main.rs                  # Đọc config, nối DB, chạy migration, mở port
    ├── lib.rs                   # Hàm app(state): ghép router, để tests/ gọi được
    ├── config.rs / state.rs / error.rs / health.rs
    ├── auth/                    # Đăng nhập, phiên, mã màn hình (screen.rs), chặn quyền (guard.rs)
    ├── push/                    # Tin tự hiện trên điện thoại, theo tài khoản và máy như auth/
    ├── shared/                  # Dùng ở từ 2 module trở lên: audit, json, pagination, phone
    └── modules/
        ├── mod.rs               # Khai báo mảng, merge router
        └── finance/             # Mảng, trùng tên mảng FE
            ├── mod.rs           # Khai báo module của mảng, merge router
            └── expenses/        # Module, trùng tên module FE
                ├── mod.rs       # Router của module
                ├── handler.rs
                ├── service.rs
                ├── repo.rs
                └── model.rs
```

Danh sách mảng và module xem bảng ở mục 1 của `fe-module-structure.md`. Module FE chỉ hiển thị dữ liệu của module khác (`overview/dashboard`) thì vẫn có module BE riêng nếu cần API tổng hợp.

## 2. Trách nhiệm từng file

Gọi một chiều: `handler -> service -> repo`.

| File | Nhiệm vụ | Cấm |
|---|---|---|
| `mod.rs` | Khai báo route kèm quyền bằng `guard(...)` | Logic, route nghiệp vụ không có `guard` |
| `handler.rs` | Đọc `Path`/`Query`/`Json`, gọi service, trả HTTP | SQL, nghiệp vụ |
| `service.rs` | Kiểm tra nghiệp vụ, mở transaction, gọi repo | SQL, kiểu của Axum |
| `repo.rs` | Câu SQL của module, nhận `impl PgExecutor<'_>` | Nghiệp vụ, tự mở transaction |
| `model.rs` | Struct đọc từ DB, DTO request/response | Truy vấn |

- Module A cần module B thì gọi `modules::<mảng>::<b>::service`. Không gọi `repo` của module khác, không đọc/ghi thẳng bảng của module khác. Ngoại lệ, chỉ đọc: báo cáo `JOIN` nhiều bảng, lấy tên để hiển thị, và `auth/` đọc bảng người dùng, nhóm quyền.
- `shared/` không import `modules/`.

## 3. Khung dùng chung mà mọi module dựa vào

| Dùng gì | Ở đâu | Để làm gì |
|---|---|---|
| `AppState` | `state.rs` | Kết nối DB |
| `AppError` | `error.rs` | Mọi lỗi trả JSON `{ code, message }`. Trùng `UNIQUE` dùng `AppError::on_unique` |
| `guard(route, action, screens)` | `auth/guard.rs` | Gắn quyền cho API, xem mục 4 |
| `Extension<CurrentUser>` | `auth/model.rs` | Người đang gọi API |
| `AppJson<T>` | `shared/json.rs` | Đọc body, dùng thay `axum::Json` |
| `PageQuery`, `Page<T>` | `shared/pagination.rs` | Phân trang, đọc `LIMIT limit + 1` để biết còn trang sau |
| `validate_positive` | `shared/number.rs` | Kiểm tra tiền, khối lượng |
| `audit::record` | `shared/audit.rs` | Ghi nhật ký chỉnh sửa |

Xem `modules/settings/users/` làm mẫu.

## 4. Phân quyền (bắt buộc với mọi API nghiệp vụ)

Theo RBAC: người dùng thuộc nhiều nhóm quyền, mỗi nhóm có quyền Xem/Thêm/Sửa/Xóa trên từng màn hình, quyền của các nhóm được cộng lại. Không có Xem thì không có 3 quyền kia.

```rust
guard(get(handler::list), View, &[LABOR_WORK_ORDERS])
    .merge(guard(post(handler::create), Create, &[LABOR_WORK_ORDERS]))
```

- Mỗi module có một mã màn hình `<mảng>.<module>` trong `auth/screen.rs`, trùng với `frontend/src/app/shared/screen-code.ts`. Thêm mã thì sửa cả hai nơi. Đổi mã phải kèm migration sửa `permission_group_screens`.
- FE gửi mã màn hình đang mở trong header `x-screen-code`. **Không tin header này:** tham số thứ 3 của `guard` ghi cứng những màn hình được dùng API, header phải nằm trong đó.
- Màn hình A cần gọi API của module B thì thêm màn hình A vào danh sách của đúng API đó, và chỉ với quyền `View`.
- Quyền theo màn hình không giấu được từng cột. Dữ liệu nhạy cảm trong màn hình (tiền, với tổ trưởng) phải có mã quyền riêng và BE không trả cột đó.
- Không ai được cấp hoặc sửa quyền mạnh hơn quyền của mình (`Permissions::covers`).
- Mỗi module có test người không có quyền bị trả 403.

## 5. Quy ước API

- URL: `/api/<mảng>/<module>` dạng kebab-case. Tham số đường dẫn theo cú pháp Axum 0.8: `/{id}`.
- JSON dạng camelCase: `#[serde(rename_all = "camelCase")]`.
- Tiền và số lượng dùng `rust_decimal::Decimal`, không dùng `f32`/`f64`. JSON trả về dạng **chuỗi** (`"12500.50"`) nên FE khai báo là `string`.
- API danh sách luôn phân trang và có `ORDER BY` cố định.
- Đổi DTO thì sửa model tương ứng ở FE trong cùng task.
- BE tự kiểm tra đăng nhập và quyền. FE ẩn nút không được tính là bảo mật.

## 6. Nghiệp vụ và an toàn

- Không bịa công thức nghiệp vụ (giá vốn, công nợ, định mức...). Chưa rõ thì hỏi user: đầu vào, công thức, cách làm tròn.
- Một thao tác ghi từ 2 câu lệnh trở lên phải nằm trong 1 transaction, mở ở service:

```rust
let mut tx = db.begin().await?;
repo::insert_receipt(&mut *tx, &input).await?;
repo::insert_movements(&mut *tx, &input.lines).await?;
tx.commit().await?;
```

- Mọi thao tác thêm/sửa/xóa ghi `audit::record` trong cùng transaction. Không đưa mật khẩu vào nhật ký.
- Dùng `sqlx::query!`/`query_as!` để SQL được kiểm tra lúc compile. Bộ lọc động dùng `QueryBuilder` với `push_bind`. Không ghép chuỗi giá trị vào SQL.
- Không `unwrap()`/`expect()` khi xử lý request. Chỉ được dùng lúc khởi động và trong test.
- Hàm service comment theo từng bước: validate, gọi repo, commit.
- Không ghi mật khẩu, token vào log hay vào code.

## 7. Kiểm tra (chạy trong `backend/`, DB dev đang bật)

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo sqlx prepare --check -- --all-targets
```

Build, clippy và test kiểm tra câu SQL theo `.sqlx/`. Thêm hoặc sửa câu SQL thì chạy `cargo sqlx prepare -- --all-targets` trước, nếu không sẽ báo `no cached data for this query`.
