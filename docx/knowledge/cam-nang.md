# Cẩm nang

**Liên quan:** `frontend/src/app/app-core/farm/guides/`, `backend/src/modules/farm/guides/`, `backend/migrations/20261228150000_create_guides.sql`, `frontend/e2e/farm-guides.spec.ts`, `backend/tests/farm_guides.rs`
**Cập nhật:** 2026-12-29

## 1. Mục đích

Nhắc việc theo giai đoạn của cây. Mỗi đồi chọn một giai đoạn, bấm một việc là giao luôn. Luật ở mục 5 của [logic.md](logic.md).

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Từng đồi đang ở giai đoạn nào, việc nào đã làm, đã giao |
| `stage/` | Chọn giai đoạn cho một đồi |
| `process/` | Thêm, sửa, xóa việc trong một giai đoạn |
| `guides.view.ts` | Gom việc theo đồi để hiện |

## 3. Giai đoạn theo tuổi cây (29/12/2026)

- View `hill_current_stages` là nơi duy nhất quyết định đồi đang ở giai đoạn nào. Cẩm nang và gợi ý ở Tổng quan đều đọc view này, đừng đọc thẳng `hill_stages` (bảng này chỉ là lựa chọn của người dùng).
- Hàm `tree_age_months` ở DB tính số tháng tuổi. Khoảng tuổi của từng giai đoạn nằm ở `guide_stages.from_month`, `to_month`.
- `isByAge`: giai đoạn do app chọn. Màn hình `stage/` khi đó chỉ cho chọn giai đoạn của tuổi đó và các giai đoạn cho trái.

## 4. Lưu ý cho người sau

- Danh sách việc có sẵn là bản nháp Claude viết theo tài liệu khuyến nông, **chờ Hy duyệt**. Không ghi liều lượng.
- Ý tưởng lấy từ app farm-diary (giấy phép GPL-3.0): chỉ lấy ý, không chép code hay nội dung.
- Khối "Nên làm lúc này" ở Tổng quan điện thoại gọi `guides::service::suggestions`.
