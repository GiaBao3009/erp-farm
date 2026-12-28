# Sự cố

**Liên quan:** `frontend/src/app/app-core/incidents/reports/`, `backend/src/modules/incidents/reports/`, `backend/migrations/20261228170000_create_incidents.sql`, `frontend/e2e/incidents-reports.spec.ts`, `backend/tests/incidents_reports.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Ghi lại chuyện hư hỏng (ống vỡ, máy hỏng, cây đổ) để không quên sửa. Hy chọn làm menu riêng.

## 2. Luồng hoạt động

Báo sự cố bằng form, hoặc nói với Nói AI rồi bấm Lưu. Sự cố chưa xử lý hiện ở pop-up Thông báo của Tổng quan. Bấm "Đã xử lý" thì ghi đã sửa thế nào.

## 3. Lưu ý cho người sau

- Quyền `incidents.reports`: Thêm là báo, Sửa là đánh dấu đã xử lý hoặc mở lại, Xóa là xóa hẳn.
- Ảnh thu nhỏ trên máy trước khi gửi (`shared/shrink-photo.ts`), lưu trong database như AI Sâu bệnh.
- Không ghi tiền sửa ở đây. Tiền sửa ghi ở Chi phí khác.
