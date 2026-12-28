# Chấm công: danh sách ngày

**Liên quan:** `frontend/src/app/app-core/labor/attendance/`, `backend/src/modules/labor/attendance/`, `backend/migrations/20261227140000_*` tới `20261227140200_*`, `frontend/e2e/labor-attendance.spec.ts`, `backend/tests/labor_attendance.rs`
**Xem thêm:** [viec-khoan.md](viec-khoan.md) (tiền của từng người)
**Cập nhật:** 2026-12-29

## 1. Mục đích

Màn hình tổ trưởng dùng hằng ngày: hôm nay có ai làm, làm việc gì, ở đồi nào, từ ngày tới ngày, vào và về lúc nào. **Không hiện tiền.** Riêng form thêm người có ô tiền khoán cho ai ghi được Tiền khoán.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Danh sách của một ngày, chấm vào, về, xong việc |
| `module/day-row/` | Một người: thẻ dọc, hoặc một dòng của bảng khi đủ rộng |
| `module/day-stats/` | Hàng số người ở đầu, mỗi chấm là một người |
| `process/` | Thêm nhiều người cùng một việc; sửa, xóa việc của một người |
| `workers/` | Sửa tên thợ gõ sai, ẩn người không làm nữa |
| `attendance.store.ts` | Hàng chờ lượt chấm khi mất sóng |
| `backend/.../attendance/service.rs` | Thợ, giờ vào, giờ về. Phần việc gọi sang `work_orders::service` |

## 3. Luồng hoạt động

- Thêm 10 người cùng một việc thì thành 10 việc khoán riêng, mỗi người một khoản tiền (Hy chốt 27/12/2026). Tên chưa có thì tạo thợ mới.
- **Ai có mặt trong danh sách của một ngày** (`repo::list_assignments`):
  1. Việc còn trong hạn (ngày đó nằm giữa từ ngày và đến ngày) và chưa xong trước ngày đó. Nhờ vậy hôm sau người đó tự có mặt.
  2. Việc trễ hạn chưa xong: chỉ hiện ở hôm nay, đứng đầu và có nhãn Trễ hạn.
  3. Ai đã được chấm ngày đó.
- **Hai cách xem.** Theo cột, 4 cột: Chưa vào làm, Đang làm, Đã về, Đã xong (`dayState` trong store). Danh sách là bảng, giữ nguyên thứ tự, để bấm Vào làm liên tục không bị dòng nhảy chỗ rồi bấm nhầm người. Lần đầu mở: màn hình rộng là Theo cột, điện thoại là Danh sách. Máy nhớ cách xem đã chọn.
- **Tên thợ gõ tay**, không chọn từ tài khoản hay nhóm quyền.
- **Giờ vào, giờ về** là giờ trên điện thoại lúc bấm. `created_at` là giờ máy chủ nhận được, để đối chiếu. Về rồi quay lại thì thêm một lượt mới.
- Quên chấm thì mở lại ngày đó, bấm Ghi bù giờ. Giờ nhập tay có chữ "sửa tay", giờ cũ nằm trong `audit_logs`.
- App không đếm công, không cộng giờ. Đủ hay chưa đủ xét theo việc có xong trong hạn không (xem `viec-khoan.md`).

**Mất sóng:** lượt chấm được lưu vào `localStorage` trước rồi mới gửi. Gửi không được thì giữ lại, gửi lại mỗi 20 giây, khi có mạng, và khi mở lại app. Mỗi lượt có mã riêng nên gửi trùng không bị ghi hai lần. BE từ chối (400, 404, 409, 422) thì báo lên màn hình và bỏ khỏi hàng chờ; hết quyền hoặc máy chủ lỗi thì giữ.

## 4. Lưu ý cho người sau

- **API của module này không trả tiền về.** Chỉ nhận `amount` lúc thêm người, thiếu quyền Tiền khoán thì báo 403. Test `leader_never_sees_the_money` chặn việc đó.
- `plotId` là `null` nghĩa là tất cả các đồi. Phải gửi rõ, thiếu hẳn thì báo lỗi.
- Hàng chờ chỉ gửi khi màn hình Danh sách ngày đang mở, vì `x-screen-code` lấy theo màn hình.
- Bấm Xong việc thì FE hỏi `GET .../finish-question` trước. Có `supplies` thì phải nhập phân thuốc đã dùng rồi mới gửi. Luồng đầy đủ ở mục 5 của [logic.md](logic.md).
- Tổ trưởng bấm Xong việc là ghi nhật ký và trừ kho được, dù không có quyền vào Nhật ký hay Kho. Ô hỏi phân thuốc có tên vật tư và số còn lại, không có tiền.
- Việc đã ghi nhật ký thì không đổi tên, loại, đồi, ngày bắt đầu và không xóa được. Mở lại việc trước.
- Xóa hoặc chuyển người cuối cùng chưa xong sang việc khác thì những người còn lại coi như xong, nhật ký tự ghi. Việc có phân thuốc thì bị chặn, vì chưa ai nhập lượng.
- Việc có từ trước ngày 28/12/2026 mang loại Việc khác.
- Thêm người, sửa giờ, bấm Xong việc vẫn cần mạng. Mới chỉ vào làm và về là lưu tạm được.
- Tổ trưởng không dời được ngày của việc đã trễ hạn, nếu không giám đốc không thấy việc bị trễ. Người có quyền Sửa ở màn hình Tiền khoán thì dời được.
- Ngày tính theo giờ Việt Nam ở cả FE (`shared/vn-time.ts`) và BE.
- Người đã có lượt chấm thì không xóa khỏi danh sách được, phải xóa lượt chấm trước.
- Quyền cho tổ trưởng: tick cả Xem, Thêm, Sửa ở "Chấm công: danh sách ngày". Không có Thêm thì không bấm Vào làm được, không có Sửa thì không bấm Về được.
