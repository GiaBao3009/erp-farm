# Chi phí: thẻ Tiền công

**Liên quan:** `frontend/src/app/app-core/labor/work-orders/`, `backend/src/modules/labor/work_orders/`, `backend/migrations/20261227130100_create_work_orders.sql`, `20261227140100_change_work_orders_to_one_worker.sql`, `frontend/e2e/labor-work-orders.spec.ts`, `backend/tests/labor_work_orders.rs`
**Sơ đồ:** [archify/viec-khoan.html](../archify/viec-khoan.html)
**Xem thêm:** [danh-sach-ngay.md](danh-sach-ngay.md) (thêm người, vào làm, xong việc), [nhan-su-luong.md](nhan-su-luong.md) (lương)
**Cập nhật:** 2026-12-30

> 28/12/2026: việc có thêm vật tư dự kiến (`work_order_supplies`) và một ảnh, ghi lúc giao việc ở Chấm công. Chỉ trừ kho khi bấm Xong việc. Luật ở mục 5 của [logic.md](logic.md).

## 1. Mục đích

Màn hình của giám đốc: xem đang cần trả bao nhiêu, ghi giá, đưa trước, trả tiền khoán và trả lương. Nằm trong menu Chi phí từ 30/12/2026, đường dẫn và mã quyền vẫn là `labor/work-orders`. Mỗi việc khoán là của **một thợ**, có tiền riêng.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Khối Cần trả, bộ lọc Cần trả, Chưa có giá, Đang làm, Đã trả, danh sách |
| `module/due-card/` | Tổng cần trả, tách tiền khoán và lương |
| `module/wage-row/` | Khung một dòng, dùng cho cả khoán và lương |
| `module/salary-wage/` | Dòng lương; ô hỏi lại trước khi trả nằm ở `shared/salaries/salary-pay-box` |
| `process/` | Điền tiền, có thể ghi cùng số cho những người làm giống việc đó |
| `module/job-wage/` | Dòng tiền khoán |
| `module/payments/` | Các lần đưa trước |
| `module/pay-box/` | Hỏi lại trước khi trả, nhập số trừ và lý do |
| `backend/.../service.rs` | Tính thành tiền, luật chuyển trạng thái, tạo và sửa việc cho module `attendance` |

## 3. Luồng hoạt động

Tổ trưởng thêm người ở Chấm công → giám đốc điền tiền → xong việc → trả tiền.

**Trạng thái:** Chưa xong ⇄ Chưa thanh toán (đã xong) → Đã thanh toán (khóa). Chưa có tiền thì chưa trả được.

**Thành tiền** (Hy chốt 27/12/2026), chỉ BE tính:

| Cách khoán | Công thức |
|---|---|
| Trọn gói | Đúng số tiền nhập vào |
| Theo số lượng | Khối lượng × đơn giá |
| Theo diện tích | Số ha × đơn giá |

Làm tròn tới 1 đồng, từ 0,5 đồng thì lên.

**Trễ hạn:** qua "đến ngày" mà chưa xong, hoặc bấm xong sau ngày đó. Đây là nghĩa của "chưa đủ công".

**Trừ tiền:** app không tự trừ. Giám đốc tự nhập số trừ và lý do lúc trả. Thực trả = thành tiền − số trừ. App giữ cả ba số.

**Ghi cùng số tiền:** chỉ áp dụng cho người cùng việc, cùng đồi, cùng từ ngày và đến ngày, **chưa có tiền**. Mỗi người được đúng số đó, không chia ra.

## 4. Lưu ý cho người sau

- `GET .../wages` trả tổng cần trả và các dòng lương. Người không có quyền Lương thì `salaries` là `null`, tổng cũng không gồm lương.
- `GET .../open-amounts` trả tiền của việc đang hiện ở Chấm công. Chỉ màn hình Chấm công gọi, với `x-screen-code` là `labor.work-orders`, nên tổ trưởng không gọi được và API Chấm công vẫn không trả tiền.
- Trả lương từ trang này gọi API Lương với mã `labor.salaries` (`asScreen` trong `shared/screen-code.ts`).
- Tiền nhập lúc thêm người (`amount` của từng người trong `POST /api/labor/attendance`) đi qua `set_first_amount`, đòi quyền Sửa của màn hình này. Gửi lại cùng số tiền thì bỏ qua, khác thì báo lỗi.
- Module này không tạo việc. Thêm, sửa, xóa việc nằm ở `attendance`, module đó gọi `work_orders::service`.
- `isLate` tính theo lúc **bấm** xong. Xong đúng hạn mà hôm sau mới bấm thì vẫn báo trễ.
- Cột `leader_id` và `worker_count` là của kiểu cũ (một tổ trưởng nhận cả khoản), không dùng nữa. Chưa xóa vì phải hỏi Hy. Việc cũ được chuyển sang, lấy tên tổ trưởng làm tên thợ.
- Ô khối lượng không nhận `1.500` vì có thể là 1500 hoặc 1,5. Xem `shared/number-input.ts`.
- Ai có quyền Sửa màn hình này đều bấm trả tiền được. Tách riêng khi làm phân quyền chi tiết.
- Trả nhầm thì chưa có cách mở khóa trong app.
- Chưa có chụp ảnh (chưa chốt nơi lưu). Tiền đã trả tự vào Chi phí theo ngày trả, xem `logic.md`.

## Trả nhiều đợt (29/12/2026)

- Mỗi lần trả là một dòng trong `work_order_payments`: ngày, số tiền, tiền từ đâu. Ghi ở nút **…**, "Đưa trước".
- Luồng ở mục 5 của [logic.md](logic.md), cách tính còn phải trả và còn nợ ở [finance.md](finance.md) mục 2.
