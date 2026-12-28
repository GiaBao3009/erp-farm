# Nhật ký canh tác

**Liên quan:** `frontend/src/app/app-core/farm/farm-logs/`, `backend/src/modules/farm/farm_logs/`, `backend/migrations/20261228100000_create_farm_logs.sql`, `frontend/e2e/farm-logs.spec.ts`, `backend/tests/farm_logs.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Ghi đã làm gì ở đồi nào, ngày nào, dùng hết bao nhiêu phân thuốc, và đồi nào còn đang cách ly thuốc.

## 2. Hy chốt ngày 28/12/2026

- Ghi nhật ký có dùng vật tư thì **tự trừ kho**. Hủy nhật ký thì hàng trở lại kho.
- **Số ngày cách ly ghi một lần cho mỗi loại thuốc** trong Kho, lần phun nào app cũng tự điền và vẫn sửa được. App không tự đoán số ngày.
- **Không để nhật ký ở Tổng quan.** Đồi đang cách ly xem ở danh sách nhật ký.
- Làm đơn giản, vì chỉ có Hy và 2, 3 người quản lý dùng.

Hy đưa mẫu có 11 loại việc. Claude rút còn 7: bón phân, phun thuốc, tưới, cắt tỉa, cắt cỏ, xử lý ra hoa, việc khác (**chờ Hy xem**). Làm đất, làm luống, che râm, xuống giống thì ghi vào Việc khác.

## 3. Cách tính

- Ngày hết cách ly = ngày phun + số ngày cách ly. Còn cách ly khi hôm nay **trước** ngày đó. Ví dụ phun ngày 1, cách ly 7 ngày thì ngày 8 hết.
- Dùng nhiều loại thuốc một lần thì form điền số ngày lớn nhất.

## 4. Luồng hoạt động

Ghi nhật ký và xuất kho nằm trong cùng một transaction: thiếu một loại thì không ghi gì cả và báo còn bao nhiêu. Module này không đọc ghi bảng kho trực tiếp mà gọi `stock::service::issue_for_farm_log` và `reverse_for_farm_log`. Câu đọc vật tư đã dùng là JOIN chỉ đọc.

Phiếu xuất do nhật ký tạo có `stock_movements.farm_log_id`. Sổ kho không cho hủy phiếu này, phải hủy ở nhật ký.

Mỗi lần ghi có `request_id`: mất sóng rồi bấm Lưu lại thì không ghi và không trừ kho hai lần.

## 5. Lưu ý cho người sau

- Quyền `farm.farm-logs` chỉ có Xem, Thêm, Xóa (Xóa là hủy). Ghi sai thì hủy rồi ghi lại, không có sửa.
- Người có quyền ghi nhật ký thì trừ được kho dù không có quyền vào menu Kho. API của nhật ký không trả tiền.
- Chỉ Phun thuốc và Xử lý ra hoa có số ngày cách ly.
- Ô chọn vật tư bỏ nhóm nông cụ, máy, vì dùng xong vẫn còn.
- Danh sách loại việc dùng chung với việc khoán và nhân sự. Thêm loại mới thì xem bảng "Muốn sửa thì sửa ở đâu" trong [logic.md](logic.md).
- Dòng tự ghi từ việc khoán có `work_orders.farm_log_id` trỏ tới, ghi chú là tên việc, `workers` là tên thợ. `request_id` do máy chủ tạo.
- Hủy dòng tự ghi ở Nhật ký thì hàng về kho, còn việc khoán vẫn là đã xong. Muốn app ghi lại thì mở lại việc rồi bấm Xong việc.
- Nhãn nhóm IRAC, FRAC trên mỗi dòng lấy từ thuốc đã dùng. `lastSprays` là lần dùng thuốc gần nhất của từng đồi, để nhắc trùng nhóm.
- Pop-up Lịch sử ở Tổng quan đọc qua `farm_logs::service::recent` và `timeline`.
- Chưa có lịch việc nhắc phun, tưới theo số ngày.
