# Nhân sự và Lương

**Liên quan:** `frontend/src/app/app-core/labor/{staff,salaries}/`, `backend/src/modules/labor/{staff,salaries}/`, `backend/migrations/20261228130000_create_staff.sql`, `frontend/e2e/labor-staff.spec.ts`, `backend/tests/labor_staff.rs`
**Cập nhật:** 2026-12-29

## 1. Mục đích

Chấm công và trả lương cho người làm thường xuyên (quản lý vườn, kỹ thuật). Khác với thợ khoán: thợ khoán ăn theo từng việc, ghi ở Danh sách ngày và Tiền khoán.

Luật Hy chốt nằm ở mục 5 của [logic.md](logic.md), không chép lại ở đây.

## 2. Cấu trúc

| Thẻ | Mã quyền | Ai dùng | Bảng |
|---|---|---|---|
| Nhân sự | `labor.staff` | Quản lý vườn chấm, Hy sửa được | `staff`, `staff_days`, `staff_day_works` |
| Lương | `labor.salaries` | Chỉ Hy | `staff_pay_rates`, `staff_payments` |

Tách làm 2 module vì API của Nhân sự **không được trả về tiền**. Quyền theo màn hình không giấu được từng cột.

Quyền của Lương: Xem, Thêm = trả lương, Sửa = đặt mức lương, Xóa = hủy lần trả bấm nhầm.

## 3. Luồng hoạt động

1. Thêm nhân sự ở thẻ Nhân sự: tên, công việc.
2. Mỗi ngày bấm Cả ngày, Nửa ngày hoặc Nghỉ. Mở ra là chọn sẵn hôm nay. Chấm bù thì bấm ngày trên lịch trước. Bấm lại đúng nút đang chọn là bỏ chấm.
   Chấm đi làm rồi thì ghi thêm được ở đồi nào, làm gì (`staff_day_works`), hiện ở màn hình Đồi canh tác. Chấm lại Nghỉ hoặc bỏ chấm thì phần này bị xóa theo.
3. Hy đặt mức lương ở thẻ Lương, mỗi người chọn lương tháng hoặc lương ngày.
4. Cuối tháng Hy bấm Trả lương. BE khóa dòng `staff`, tính lại số tiền, so với số đang hiện trên màn hình (`amount`), khớp mới ghi `staff_payments`.
5. Có dòng trong `staff_payments` là tháng đó khóa chấm công. Hủy lần trả thì mở lại.
6. Trang Chi phí gọi `salaries::service::paid_total` để cộng lương theo ngày trả.

## 4. Lưu ý cho người sau

- `staff_payments` giữ mức lương, ngày công, số tiền **lúc trả**. Đổi mức lương sau đó không làm đổi tháng cũ.
- Tháng chưa trả thì tính theo mức lương hiện tại, chưa có lịch sử mức lương theo thời gian.
- Người không có quyền xem Lương mở Chi phí: `salaries` là `null` và `total` cũng không gồm lương. Đừng trả tổng có lương cho người này, vì trừ ngược là ra lương.
- Chọn được Tất cả các đồi (`plot_id` trống), ví dụ tưới cả vườn. Luật ở mục 5 của [logic.md](logic.md).
- Phần ở đồi nào, làm gì không đổi ngày công, nên tháng đã trả lương vẫn ghi được.
- Ngày chưa chấm không tính là đi làm, cũng không tính là nghỉ.
- Người nghỉ hẳn thì bỏ tick "Còn làm ở vườn", không xóa.
- Chưa có: tạm ứng lương, thưởng, trừ tiền, nghỉ phép có lương, bảo hiểm. Hy chưa yêu cầu, muốn thêm thì hỏi.
