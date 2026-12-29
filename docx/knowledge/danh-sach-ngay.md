# Chấm công: thợ khoán theo hạn việc

**Liên quan:** `frontend/src/app/app-core/labor/attendance/`, `backend/src/modules/labor/attendance/`, `backend/migrations/20261227140000_*` tới `20261227140200_*`, `frontend/e2e/labor-attendance.spec.ts`, `backend/tests/labor_attendance.rs`
**Xem thêm:** [viec-khoan.md](viec-khoan.md) (tiền của từng người), [nhan-su-luong.md](nhan-su-luong.md) (người làm tháng, nằm ở đầu trang này)
**Cập nhật:** 2026-12-30

## 1. Mục đích

Màn hình tổ trưởng dùng hằng ngày: ai đang nhận việc gì, ở đồi nào, đã vào làm chưa, xong chưa, có quá hạn không. **Tổ trưởng không thấy tiền**; ai xem được Tiền công thì thấy thêm giá từng việc. Không trả tiền ở đây.

Bảng tình trạng và luật Hy chốt nằm ở mục 5 của [logic.md](logic.md).

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Người làm tháng ở trên (`shared/staff-days`), thợ khoán ở dưới |
| `module/job-row/` | Một việc khoán: tình trạng, thanh hạn, nút Vào làm hoặc Xong việc |
| `attendance.view.ts` | Tình trạng, thứ tự, số ngày trễ |
| `process/` | Thêm nhiều người cùng một việc; sửa, xóa việc của một người |
| `workers/` | Sửa tên thợ gõ sai, ẩn người không làm nữa |
| `attendance.store.ts` | Hàng chờ lượt Vào làm khi mất sóng |
| `backend/.../attendance/service.rs` | Thợ, ngày vào làm. Phần việc gọi sang `work_orders::service` |

## 3. Luồng hoạt động

- Thêm 10 người cùng một việc thì thành 10 việc khoán riêng, mỗi người một khoản tiền (Hy chốt 27/12/2026). Tên chưa có thì tạo thợ mới.
- **Việc nào hiện** (`repo::list_assignments`): mọi việc chưa xong, và việc xong trong hôm nay. Trang không chọn ngày. Việc quá hạn đứng đầu.
- **Vào làm** ghi một dòng trong `attendance_entries`, giờ là giờ trên điện thoại lúc bấm. `startedOn` là ngày của dòng đầu tiên. Bấm nhầm thì `DELETE .../{id}/start`.
- **Xong việc** như cũ: tự ghi nhật ký, việc có phân thuốc thì hỏi lượng.
- **Tên thợ gõ tay**, không chọn từ tài khoản hay nhóm quyền.
- Nút Thêm người mở form có hai lựa chọn Thợ khoán, Người làm tháng (`shared/add-person`). Hai form là hai đường dẫn `labor/attendance/process` và `labor/staff/process`.

**Mất sóng:** lượt Vào làm được lưu vào `localStorage` trước rồi mới gửi. Gửi không được thì giữ lại, gửi lại mỗi 20 giây, khi có mạng, và khi mở lại app. Mỗi lượt có mã riêng nên gửi trùng không bị ghi hai lần. BE từ chối (400, 404, 409, 422) thì báo lên màn hình và bỏ khỏi hàng chờ; hết quyền hoặc máy chủ lỗi thì giữ.

## 4. Lưu ý cho người sau

- **API của module này không trả tiền về.** Giá trên từng dòng lấy riêng ở `work-orders/open-amounts`, chỉ khi có quyền xem Tiền công. Chỉ nhận `amount` lúc thêm người, thiếu quyền Tiền khoán thì báo 403. Test `leader_never_sees_the_money` chặn việc đó.
- `plotId` là `null` nghĩa là tất cả các đồi. Phải gửi rõ, thiếu hẳn thì báo lỗi.
- Hàng chờ chỉ gửi khi màn hình Chấm công đang mở, vì `x-screen-code` lấy theo màn hình.
- Bấm Xong việc thì FE hỏi `GET .../finish-question` trước. Có `supplies` thì phải nhập phân thuốc đã dùng rồi mới gửi. Luồng đầy đủ ở mục 5 của [logic.md](logic.md).
- Tổ trưởng bấm Xong việc là ghi nhật ký và trừ kho được, dù không có quyền vào Nhật ký hay Kho. Ô hỏi phân thuốc có tên vật tư và số còn lại, không có tiền.
- Việc đã ghi nhật ký thì không đổi tên, loại, đồi, ngày bắt đầu và không xóa được. Mở lại việc trước.
- Xóa hoặc chuyển người cuối cùng chưa xong sang việc khác thì những người còn lại coi như xong, nhật ký tự ghi. Việc có phân thuốc thì bị chặn, vì chưa ai nhập lượng.
- Việc có từ trước ngày 28/12/2026 mang loại Việc khác.
- Thêm người, bấm Xong việc vẫn cần mạng. Chỉ Vào làm là lưu tạm được.
- Cột giờ về và API giờ về còn giữ cho số liệu cũ, màn hình không dùng nữa.
- Tổ trưởng không dời được ngày của việc đã trễ hạn, nếu không giám đốc không thấy việc bị trễ. Người có quyền Sửa ở màn hình Tiền công thì dời được.
- Ngày tính theo giờ Việt Nam ở cả FE (`shared/vn-time.ts`) và BE.
- Người đã có lượt chấm thì không xóa khỏi danh sách được, phải xóa lượt chấm trước.
- Quyền cho tổ trưởng: tick cả Xem, Thêm, Sửa ở "Chấm công: thợ khoán". Không có Thêm thì không bấm Vào làm được, không có Sửa thì không bấm Xong việc được.
