# Kho vật tư

**Liên quan:** `frontend/src/app/app-core/warehouse/stock/`, `backend/src/modules/warehouse/stock/`, `backend/migrations/20261228090000_create_stock.sql`, `frontend/e2e/warehouse-stock.spec.ts`, `backend/tests/warehouse_stock.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Biết trong kho còn gì, bao nhiêu, đã dùng cho đồi nào, và tiền hàng còn lại. Bản gọn cho vườn có một kho: không có chuyển kho, đơn đặt mua, nợ nhà cung cấp.

## 2. Hy chốt ngày 28/12/2026

- Theo dõi 4 nhóm: phân bón, thuốc, nông cụ và máy, đồ khác (xăng dầu, ống tưới).
- Khi lấy ra dùng thì ghi: lấy gì, bao nhiêu, cho đồi nào. Có thêm lựa chọn "Dùng chung cả vườn" cho xăng dầu, dụng cụ (Hy chưa góp ý lựa chọn này).
- **Không theo dõi hạn dùng.**
- Báo sắp hết khi số còn lại xuống **dưới** mức tối thiểu Hy tự đặt cho từng loại. Để trống thì không báo.
- Khi nhập thì ghi giá mua của **1 đơn vị**.
- Tiền hàng trong kho tính theo **nhập trước xuất trước**.

## 3. Cách tính tiền hàng

Hàng cũ coi như dùng trước, nên số còn lại thuộc về những lần nhập mới nhất. Lấy lần lượt từ lần nhập mới nhất cho đủ số còn lại, phần lấy của mỗi lần nhân với giá của lần đó, rồi cộng lại.

Ví dụ: mua 50 kg giá 14.000 đ, rồi 50 kg giá 16.000 đ, đã dùng 30 kg. Còn 20 x 14.000 + 50 x 16.000 = 1.080.000 đ.

- Thứ tự theo ngày nhập, cùng ngày thì phiếu ghi trước đứng trước.
- Mỗi vật tư làm tròn tới 1 đồng, từ 0,5 thì lên.
- Phiếu chưa ghi giá thì phần hàng đó không được tính, app hiện "chưa ghi giá".
- Tính ở BE, trong câu SQL `repo::list_values`. FE không tính tiền.

## 4. Cấu trúc file

| File (FE) | Vai trò |
|---|---|
| `get-list/` | Số còn lại, tiền hàng, lọc theo nhóm và sắp hết |
| `supply/` | Thêm, sửa, ẩn, xóa vật tư |
| `receive/`, `issue/` | Phiếu nhập kho, phiếu xuất dùng |
| `history/` | Sổ kho, hủy phiếu ghi sai |

## 5. Luồng hoạt động

`supplies.quantity` là số còn lại, chỉ đổi trong cùng transaction với `stock_movements`. Khi xuất thì khóa dòng vật tư trước khi kiểm tra đủ hàng.

Phiếu đã ghi thì không sửa, không xóa. Ghi sai thì bấm "Hủy phiếu": app thêm một dòng `reversal` và trả lại số trong kho. Phiếu nhập mà hàng đã xuất bớt thì phải hủy phiếu xuất trước.

Mỗi phiếu có `request_id`: mất sóng rồi bấm Lưu lại thì không ghi hai lần.

## 6. Lưu ý cho người sau

- **Tiền tách thành quyền riêng `warehouse.prices`** ("Kho: giá mua và tổng tiền"), không có màn hình riêng. Không có quyền này thì API trả `null` ở mọi ô tiền và không nhận giá mua. Tổ trưởng chỉ nên có `warehouse.stock`.
- Quyền Xóa của `warehouse.stock` gồm cả hủy phiếu.
- Chưa có cách điền giá bù cho phiếu nhập đã ghi. Muốn sửa giá thì hủy phiếu rồi nhập lại.
- Thuốc có thêm số ngày cách ly (`supplies.quarantine_days`) để nhật ký phun tự điền.
- Phiếu do Nhật ký canh tác tự tạo thì hủy ở nhật ký, xem `nhat-ky-canh-tac.md`.
- Thuốc có hoạt chất, trị gì, nhóm IRAC hoặc FRAC. Bảng tra là `moa_ingredients`, xem luật ở `logic.md`. Mỗi vật tư có một ảnh nhỏ (`supplies.photo`).
- Nút chụp nhãn gọi `/api/ai/assistant/labels`, chưa có khóa AI thì vẫn nhập tay được.
- Hóa đơn chụp ở Nói AI tạo phiếu nhập qua `stock::service`, xem `noi-ai.md`.
- Vật tư đã nhập kho thì không đổi đơn vị và không xóa được, chỉ ẩn.
- Tiền mua của phiếu nhập tự vào Chi phí theo ngày nhập, xem `logic.md`.
- Không có kiểm kê (Hy chọn không cần 28/12/2026). Kho thực tế lệch với app thì ghi phiếu nhập hoặc xuất kèm ghi chú.
- Màn hình Tổng quan lấy danh sách sắp hết qua `stock::service::list_low`, cần quyền xem Kho.

## Trả bằng gì lúc nhập kho (29/12/2026)

- Có ghi giá thì chọn thêm: tiền mặt, ngân hàng, người trả hộ hoặc **mua chịu**. Không ghi giá thì không hỏi.
- Mua chịu thì cần tên người bán, có thể ghi ngày hẹn trả. App tự tạo một dòng ở Tài chính, Còn phải trả. Hủy phiếu thì dòng đó mất theo; đã trả một phần thì phải xóa lần trả trước.
- Cách tính vào Chi phí và quỹ: [finance.md](finance.md) mục 3 và 6.
