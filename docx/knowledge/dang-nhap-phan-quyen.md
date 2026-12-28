# Đăng nhập và phân quyền

**Liên quan:** `backend/src/auth/`, `backend/src/modules/settings/`, `frontend/src/app/services/`, `frontend/src/app/app-login/`, `frontend/src/app/app-core/settings/`
**Cập nhật:** 2026-12-29

## 1. Mục đích

Quản trị tạo tài khoản, đưa người vào nhóm quyền, tick quyền Xem/Thêm/Sửa/Xóa cho từng màn hình.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `backend/src/auth/screen.rs` | Danh sách mã màn hình và các quyền của từng màn hình |
| `backend/src/auth/guard.rs` | Kiểm tra đăng nhập, kiểm tra quyền từng API |
| `backend/src/auth/permission.rs` | Cộng quyền các nhóm, so quyền ai mạnh hơn |
| `frontend/src/app/shared/screen-code.ts` | Mã màn hình bên FE, phải trùng `screen.rs` |
| `frontend/src/app/services/api-interceptor.ts` | Tự gắn `x-screen-code` |
| `frontend/src/app/services/auth-guard.ts` | Chặn mở trang khi chưa đăng nhập hoặc không có quyền |

## 3. Luồng hoạt động

**Đăng nhập:** số điện thoại + mật khẩu → BE tạo phiên 30 ngày, đặt token vào cookie `HttpOnly` → DB chỉ lưu mã băm của token.

**Gọi API:** cookie + `x-screen-code` → có đăng nhập không → màn hình đó có được dùng API này không → người này có quyền trên màn hình đó không → chạy.

**Quyền** đọc lại từ DB ở mỗi request nên đổi quyền hay khóa tài khoản có hiệu lực ngay. Menu trên máy người dùng cập nhật khi họ mở lại app.

## 4. Lưu ý cho người sau

- Nhóm **Quản trị** có sẵn, luôn đủ mọi quyền, không sửa quyền và không xóa được. Luôn phải còn ít nhất 1 quản trị đang hoạt động.
- Người không phải quản trị chỉ quản lý được người và nhóm có quyền không vượt quá quyền của mình.
- Sai mật khẩu 5 lần thì khóa 15 phút, **riêng nhóm Quản trị không bị khóa** (Hy chốt 29/12/2026). Vì vậy mật khẩu quản trị phải dài và khó đoán, nhất là khi app lên mạng. Câu báo lỗi giống nhau dù số điện thoại có tồn tại hay không.
- Tài khoản mới và tài khoản vừa được đặt lại mật khẩu phải đổi mật khẩu trước khi dùng.
- Người dùng không xóa được, chỉ khóa, để giữ lịch sử sổ sách.
- Quản trị đầu tiên tạo từ `ADMIN_PHONE`, `ADMIN_PASSWORD` khi DB chưa có ai. Tạo xong rồi thì sửa `.env` không đổi được mật khẩu, phải đổi trong app. Khi deploy phải đổi hai giá trị này.
- Danh sách người dùng và nhóm trên giao diện lấy tối đa 100 dòng, chưa có nút sang trang.
- **Không làm đăng nhập Google/Facebook** (Hy chốt 27/12/2026). Chỉ quản trị tạo tài khoản. Quên mật khẩu thì quản trị đặt lại, tự lấy lại mật khẩu để sau.
