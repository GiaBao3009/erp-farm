# Người làm tháng và Lương

**Liên quan:** `frontend/src/app/shared/{staff-days,salaries,add-person}/`, `frontend/src/app/app-core/labor/{staff,salaries}/`, `backend/src/modules/labor/{staff,salaries}/`, `backend/migrations/20261228130000_create_staff.sql`, `20261230090000_add_staff_start_and_end.sql`, `frontend/e2e/labor-staff.spec.ts`, `backend/tests/labor_staff.rs`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Chấm công và trả lương cho người làm thường xuyên (quản lý vườn, kỹ thuật). Khác với thợ khoán: thợ khoán ăn theo từng việc, xem [danh-sach-ngay.md](danh-sach-ngay.md).

Luật Hy chốt nằm ở mục 5 của [logic.md](logic.md), không chép lại ở đây.

## 2. Cấu trúc

| Phần | Mã quyền | Ai dùng | Bảng |
|---|---|---|---|
| Người làm tháng, đầu trang Chấm công | `labor.staff` | Quản lý vườn chấm, Hy sửa được | `staff`, `staff_days`, `staff_day_works` |
| Lương, trong Chi phí → Tiền công | `labor.salaries` | Chỉ Hy | `staff_pay_rates`, `staff_payments` |

Tách làm 2 module vì API chấm công **không được trả về tiền**. Quyền theo màn hình không giấu được từng cột.

Quyền của người làm tháng: Xem, Thêm = thêm người, Sửa = chấm công, **Xóa = cho nghỉ hẳn**. Nhóm quyền có từ trước 30/12/2026 phải tick thêm Xóa.

Quyền của Lương: Xem, Thêm = trả lương, Sửa = đặt mức lương, Xóa = hủy lần trả bấm nhầm.

## 3. Luồng hoạt động

1. Chấm công → Thêm người → Người làm tháng: tên, công việc, ngày vào làm. Ai có quyền Lương thì nhập luôn mức lương.
2. Mỗi ngày bấm Cả ngày, Nửa ngày hoặc Nghỉ ngay trên dòng của từng người. Chấm bù thì bấm tên để mở lịch, chọn ngày trước. Bấm lại đúng nút đang chọn là bỏ chấm.
   Chấm đi làm rồi thì ghi thêm được ở đồi nào, làm gì (`staff_day_works`), hiện ở màn hình Đồi canh tác. Chấm lại Nghỉ hoặc bỏ chấm thì phần này bị xóa theo.
3. Đổi mức lương thì bấm **…** rồi Mức lương, mỗi người chọn lương tháng hoặc lương ngày.
4. Cuối tháng Hy bấm Trả lương ở Tiền công. BE khóa dòng `staff`, tính lại số tiền, so với số đang hiện trên màn hình (`amount`), khớp mới ghi `staff_payments`.
5. Có dòng trong `staff_payments` là tháng đó khóa chấm công. Hủy lần trả thì mở lại.
6. Trang Chi phí gọi `salaries::service::paid_total` để cộng lương theo ngày trả.

## 4. Lưu ý cho người sau

- `staff_payments` giữ mức lương, ngày công, số tiền **lúc trả**. Đổi mức lương sau đó không làm đổi tháng cũ.
- Tháng chưa trả thì tính theo mức lương hiện tại, chưa có lịch sử mức lương theo thời gian.
- Người không có quyền xem Lương mở Chi phí: `salaries` là `null` và `total` cũng không gồm lương. Đừng trả tổng có lương cho người này, vì trừ ngược là ra lương.
- Chọn được Tất cả các đồi (`plot_id` trống), ví dụ tưới cả vườn. Luật ở mục 5 của [logic.md](logic.md).
- Phần ở đồi nào, làm gì không đổi ngày công, nên tháng đã trả lương vẫn ghi được.
- Ngày chưa chấm không tính là đi làm, cũng không tính là nghỉ.
- Nghỉ hẳn: `PUT .../{id}/left` ghi `ended_on` là hôm nay, không xóa. Làm lại thì xóa `ended_on`. Người bị tắt "Còn làm" từ trước không có ngày nghỉ nên không chia lương theo ngày.
- Vào hoặc nghỉ hẳn giữa tháng: lương tháng chia theo số ngày, API trả `part` để màn hình ghi "16/31 ngày, vào làm 16/12".
- Chưa có: tạm ứng lương, thưởng, trừ tiền, nghỉ phép có lương, bảo hiểm. Hy chưa yêu cầu, muốn thêm thì hỏi.
