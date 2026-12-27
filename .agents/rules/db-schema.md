---
trigger: model_decision
description: Quy ước thiết kế bảng PostgreSQL và migration (đặt tên, kiểu dữ liệu, khóa, index, tồn kho). Đọc khi tạo hoặc sửa bảng, viết SQL.
---

# Chuẩn database (PostgreSQL)

## 1. SQL đặt ở đâu

| Loại SQL | Nơi đặt |
|---|---|
| `CREATE`/`ALTER`/`DROP` | `backend/migrations/` |
| Truy vấn | `backend/src/modules/<mang>/<module>/repo.rs` |
| Dữ liệu mẫu cho dev | `backend/seeds/` |
| Danh mục bắt buộc phải có (đơn vị tính, vai trò) | `backend/migrations/` |

Không sửa bảng bằng tay qua pgAdmin/DBeaver.

## 2. Migration

- Tạo bằng `sqlx migrate add <ten>`, mỗi file một thay đổi.
- File đã merge hoặc đã chạy ở máy khác thì **không sửa, không xóa**: SQLx so checksum và sẽ báo lỗi. Muốn đổi thì thêm file mới.
- Xóa cột/bảng hoặc đổi kiểu dữ liệu: phải hỏi user trước.
- Thêm cột `NOT NULL` vào bảng đã có dữ liệu: thêm cột cho phép null, điền dữ liệu, rồi mới `SET NOT NULL`.

## 3. Đặt tên và kiểu dữ liệu

- Bảng: snake_case, số nhiều (`stock_movements`). Khóa ngoại: `<so_it>_id` (`crop_id`).
- Index: `idx_<bang>_<cot>`. Ràng buộc: `chk_<bang>_<y_nghia>`, `uq_<bang>_<cot>`.

| Dữ liệu | Kiểu | Không dùng |
|---|---|---|
| Khóa chính | `UUID DEFAULT uuidv7()` | `SERIAL` |
| Tiền | `NUMERIC(18, 2)` | `FLOAT`, `REAL`, `MONEY` |
| Số lượng | `NUMERIC(18, 3)` | `FLOAT` |
| Thời điểm | `TIMESTAMPTZ` | `TIMESTAMP` |
| Ngày (gieo, thu hoạch) | `DATE` | `TEXT` |
| Chuỗi | `TEXT` | `VARCHAR(255)` theo thói quen |
| Trạng thái | `TEXT` + `CHECK` | Số không rõ nghĩa |

`uuidv7()` có sẵn từ PostgreSQL 18.

## 4. Mẫu bảng

```sql
CREATE TABLE crops (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    code       TEXT NOT NULL,
    name       TEXT NOT NULL,
    status     TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_crops_code UNIQUE (code),
    CONSTRAINT chk_crops_status CHECK (status IN ('active', 'archived'))
);
```

- Bảng nào cũng có `id`, `created_at`. Bảng sửa được thì có thêm `updated_at`, câu `UPDATE` phải tự gán `updated_at = now()`.
- Quy tắc dữ liệu đặt ngay ở DB: `NOT NULL`, `CHECK`, `UNIQUE`, khóa ngoại.
- PostgreSQL không tự tạo index cho khóa ngoại, phải tự tạo.
- Khóa ngoại mặc định `ON DELETE RESTRICT`. `CASCADE` chỉ dùng cho dòng chi tiết của phiếu nháp, bảng nối (người dùng ↔ nhóm quyền) và phiên đăng nhập.

## 5. Tồn kho và chứng từ

- Mỗi lần nhập/xuất/điều chỉnh là một dòng mới trong `stock_movements`. Dòng đã ghi thì không sửa, không xóa; sai thì ghi dòng đảo.
- Nếu cần bảng số tồn hiện tại để đọc nhanh thì cập nhật trong cùng transaction với `stock_movements`.
- Khi xuất kho phải khóa dòng tồn (`SELECT ... FOR UPDATE`) trước khi kiểm tra đủ hàng, để hai người xuất cùng lúc không làm âm kho.
- Chứng từ đã ghi sổ không xóa, chỉ chuyển trạng thái hủy.
