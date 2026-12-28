# Đồi và lô

**Liên quan:** `frontend/src/app/app-core/farm/plots/`, `backend/src/modules/farm/plots/`, `backend/migrations/20261227130000_create_hills_plots.sql`, `frontend/e2e/farm-plots.spec.ts`, `backend/tests/farm_plots.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Khai báo đồi và lô để việc khoán, chi phí, nhật ký gắn vào.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Đồi kèm các lô |
| `process/` | Thêm, sửa, ẩn, xóa **lô** |
| `hill/` | Thêm, sửa, xóa **đồi** |
| `module/hill-today/` | Khối Hôm nay của một đồi: ai đang làm gì |
| `plots.view.ts` | Gom người theo việc cho khối Hôm nay |

## 3. Luồng hoạt động

`GET /api/farm/plots` trả về đồi kèm lô. Lô ghi qua `/api/farm/plots`, đồi ghi qua `/api/farm/plots/hills`.

`GET /api/farm/plots/today` trả về thợ khoán trong Danh sách ngày hôm nay và nhân sự đã ghi ở từng lô, không có tiền. Tải lại mỗi phút và khi mở lại app. Người có quyền xem Đồi canh tác thì thấy, không cần quyền Chấm công.

## 4. Lưu ý cho người sau

- Migration tạo sẵn 5 đồi, mỗi đồi một lô, theo kế hoạch. Tên "Đồi 1", "Lô 1" là **tên tạm**, diện tích để trống, chờ Hy cung cấp.
- Lô đã có dữ liệu thì không xóa được, chỉ ẩn. Khóa ngoại ở DB là nơi chặn, nên bảng mới nối tới `plots` không được dùng `ON DELETE CASCADE`.
- Lô đã ẩn không chọn được khi ghi việc mới, việc cũ vẫn hiện.
- Đồi 5 còn là đất rừng (Hy cho biết 27/12/2026), lô tạm của đồi này đã ẩn. `hills.map_number` là vị trí của đồi trên bản đồ Tổng quan.
- Tổng diện tích các lô chưa so với diện tích đồi.
