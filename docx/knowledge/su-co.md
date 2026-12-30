# Sự cố

**Liên quan:** `frontend/src/app/app-core/incidents/reports/`, `backend/src/modules/incidents/reports/`, `backend/migrations/20261228170000_create_incidents.sql`, `frontend/e2e/incidents-reports.spec.ts`, `backend/tests/incidents_reports.rs`, `backend/src/push/`, `backend/tests/push.rs`, `backend/migrations/20261229080000_create_push_subscriptions.sql`, `frontend/src/app/services/push.service.ts`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Ghi lại chuyện hư hỏng (ống vỡ, máy hỏng, cây đổ) để không quên sửa. Là thẻ thứ hai của Đồi canh tác, có số chưa xử lý (Hy chốt 30/12/2026). Đường dẫn và mã quyền vẫn là `incidents/reports`, ai chỉ có quyền này vẫn thấy menu Đồi canh tác.

## 2. Luồng hoạt động

Báo sự cố bằng form, hoặc nói với Nói AI rồi bấm Lưu. Sự cố chưa xử lý hiện ở pop-up Thông báo của Tổng quan. Bấm "Đã xử lý" thì ghi đã sửa thế nào.

Lưu xong thì máy chủ gửi tin (Web Push) tới những máy đã bật. Luật ai nhận tin ở `logic.md`.

## 3. Lưu ý cho người sau

- Quyền `incidents.reports`: Thêm là báo, Sửa là đánh dấu đã xử lý hoặc mở lại, Xóa là xóa hẳn.
- Ảnh thu nhỏ trên máy trước khi gửi (`shared/shrink-photo.ts`), lưu trong database như ảnh sâu bệnh.
- Không ghi tiền sửa ở đây. Tiền sửa ghi ở Chi phí khác.

### Tin về điện thoại

- **Chỉ chạy khi app có địa chỉ https** (hoặc bản build mở bằng `localhost`). `npm start` không có service worker nên nút bật chỉ hiện lời nhắc.
- iPhone phải thêm app vào Màn hình chính rồi mở từ đó mới bật được (iOS 16.4 trở lên). Android dùng Chrome là được.
- Máy chủ phải gọi ra được `fcm.googleapis.com`, `*.push.apple.com`, `*.push.services.mozilla.com`, `*.notify.windows.com`. Địa chỉ khác bị từ chối, để không ai lợi dụng máy chủ gọi vào mạng nội bộ (`push/client.rs`).
- Khóa ký tự tạo lần đầu, nằm trong bảng `push_keys`. Xóa khóa này thì mọi máy phải tắt rồi bật lại.
- Mỗi máy gắn với một phiên đăng nhập (`push_subscriptions.session_id`), nên đăng xuất, đổi mật khẩu là tự hết. Phiên dài 30 ngày: hết phiên thì ngừng tin cho tới khi đăng nhập lại.
- `WEATHER_CONTACT` trong `.env` cũng được gửi cho hãng làm địa chỉ liên hệ. Để trống thì dùng địa chỉ mẫu, Apple có thể từ chối (chưa thử).
- API `/api/push` theo tài khoản và máy như `/api/auth/me` nên không dùng `guard(...)`. Quyền xem Sự cố kiểm tra trong `push/service.rs`.
- **Chưa thử với điện thoại thật**: đã thử mã hóa bằng thư viện khác và thử hiện tin, bấm tin trên Chromium. Khi app lên mạng thì phải thử trên máy của Hy.
