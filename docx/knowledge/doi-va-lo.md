# Đồi

**Liên quan:** `frontend/src/app/app-core/farm/plots/`, `backend/src/modules/farm/plots/`, `backend/migrations/20261227130000_create_hills_plots.sql`, `frontend/e2e/farm-plots.spec.ts`, `backend/tests/farm_plots.rs`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Khai báo đồi để việc khoán, chi phí, nhật ký gắn vào. Màn hình không có lô (Hy chốt 28/12/2026).

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Các đồi. Tên đồi là viên thuốc có hình cây bút, bấm vào để sửa diện tích, số cây (Hy chọn 29/12/2026) |
| `process/` | Thêm, sửa, xóa đồi |
| `trees/` | Sổ cây của một đồi: cây chết, trồng dặm |
| `module/hill-today/` | Khối Hôm nay của một đồi: ai đang làm gì |
| `plots.view.ts` | Gom người theo việc cho khối Hôm nay |

## 3. Luồng hoạt động

`GET /api/farm/plots` trả về đồi kèm lô ngầm. Thêm, sửa, xóa đồi qua `/api/farm/plots/hills`, máy chủ tự tạo, sửa, xóa lô ngầm theo.

`GET /api/farm/plots/today` trả về thợ khoán trong Danh sách ngày hôm nay và nhân sự đã ghi ở từng đồi, không có tiền. Tải lại mỗi phút và khi mở lại app. Người có quyền xem Đồi canh tác thì thấy, không cần quyền Chấm công.

**Sổ cây:** `GET /api/farm/plots/{plotId}/trees`, ghi và xóa qua `/api/farm/plots/tree-changes`. Mỗi lần ghi cập nhật `plots.tree_count` và thêm dòng `tree_changes` trong cùng transaction. Vẫn sửa thẳng số cây trong form đồi được, khi đếm lại cả đồi.

Dòng cây chết có `place` (vị trí) và ảnh. Dòng trồng dặm nối tới dòng cây chết qua `dead_change_id`. View `tree_missing` tính mỗi chỗ còn thiếu mấy cây. Dòng trồng dặm ghi trước 29/12/2026 chưa nối nên không trừ vào số cần dặm.

**Tháng trồng, tuổi cây:** `plots.planting_month` đi kèm `planting_year`. API trả `age` (năm thứ mấy, được mấy năm mấy tháng), tính ở BE. Thẻ đồi hiện số cây và tuổi cây là hai số to nhất, tuổi cây không bấm được, không có nút Cẩm nang (Hy chốt 30/12/2026). `lastLog` là dòng nhật ký gần nhất, tính cả việc ghi cho tất cả các đồi. Ô Diện tích, Số cây còn "Chưa ghi" thì bấm vào mở trang sửa đồi.

## 4. Lưu ý cho người sau

- **Lô ngầm:** mỗi đồi có đúng một dòng trong `plots`. Việc, nhật ký, kho, ảnh sâu bệnh đều gắn `plot_id`, nên giữ bảng này. Số cây, năm trồng, đang canh tác nằm ở `plots`; tên, diện tích nằm ở `hills`. API vẫn trả `plotName` nhưng màn hình không hiện.
- Muốn chia lô lại sau này: thêm lại màn hình lô, bỏ luật một đồi một lô ở `service.rs`, hiện `plotName` cạnh tên đồi.
- Migration tạo sẵn 5 đồi, mỗi đồi một lô, theo kế hoạch. Tên "Đồi 1", "Lô 1" là **tên tạm**, diện tích để trống, chờ Hy cung cấp.
- Đồi đã có dữ liệu thì không xóa được, chỉ bỏ tick "Đang canh tác". Khóa ngoại ở DB là nơi chặn, nên bảng mới nối tới `plots` không được dùng `ON DELETE CASCADE`.
- Đồi chưa canh tác không chọn được khi ghi việc mới, việc cũ vẫn hiện.
- Đồi 5 còn là đất rừng (Hy cho biết 27/12/2026), lô tạm của đồi này đã ẩn. `hills.map_number` là vị trí của đồi trên bản đồ Tổng quan.
