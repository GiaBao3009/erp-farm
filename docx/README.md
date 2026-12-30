# Mục lục `docx/`

> Agent: đọc file này trước, rồi **chỉ mở file liên quan tới task**. Thêm/xóa file trong `docx/` thì cập nhật bảng dưới.

## Chung

| File | Nội dung | Đọc khi |
|---|---|---|
| [handoff.md](handoff.md) | Trạng thái hiện tại, việc tiếp theo, vướng mắc | **Luôn đọc đầu mỗi phiên** |

## `knowledge/`: kiến thức dự án

| File | Nội dung | Đọc khi |
|---|---|---|
| [knowledge/ke-hoach-san-pham.md](knowledge/ke-hoach-san-pham.md) | Nghiệp vụ, vai trò, dữ liệu, thứ tự làm, điểm chờ Hy chốt | **Trước khi làm bất kỳ tính năng nào** |
| [knowledge/logic.md](knowledge/logic.md) | Ngữ cảnh, ai thấy gì, dữ liệu chảy qua các phần, mọi công thức Hy đã chốt | **Trước khi viết code nghiệp vụ** |
| [knowledge/finance.md](knowledge/finance.md) | **Mọi cách tính tiền:** chi phí, quỹ, tiền mặt và ngân hàng, vay, còn phải trả, nợ thợ, trả hộ | Sửa hoặc thêm bất kỳ con số tiền nào |
| [knowledge/design.md](knowledge/design.md) | **Mọi luật thiết kế giao diện:** khung máy tính, app điện thoại, màu, chữ, nút, danh sách, luật từng màn | Thiết kế hoặc sửa bất kỳ màn hình nào |
| [knowledge/frontend-khung.md](knowledge/frontend-khung.md) | Khung FE: menu, chữ, màu, khối giao diện dùng chung, 3 cỡ màn hình, PWA, proxy | Thêm màn hình, sửa giao diện chung |
| [knowledge/backend-khung.md](knowledge/backend-khung.md) | Khung BE: cấu hình, DB dev, lỗi, API kiểm tra | Thêm module BE, chạy BE, deploy |
| [knowledge/dang-nhap-phan-quyen.md](knowledge/dang-nhap-phan-quyen.md) | Đăng nhập, phiên, nhóm quyền, `x-screen-code` | Thêm màn hình/API, sửa quyền |
| [knowledge/danh-sach-ngay.md](knowledge/danh-sach-ngay.md) | Chấm công, phần thợ khoán: vào làm, xong việc, quá hạn, lưu tạm khi mất sóng | Sửa Chấm công, làm lưu tạm cho màn hình khác |
| [knowledge/viec-khoan.md](knowledge/viec-khoan.md) | Thẻ Tiền công: công thức tiền khoán, trễ hạn, trừ tiền, trạng thái | Sửa Tiền công, làm Chi phí |
| [knowledge/nhan-su-luong.md](knowledge/nhan-su-luong.md) | Người làm tháng: chấm công theo ngày, mức lương, trả lương, khóa tháng, nghỉ hẳn | Sửa Người làm tháng, Lương |
| [knowledge/tong-quan-thoi-tiet.md](knowledge/tong-quan-thoi-tiet.md) | Màn hình Tổng quan, bản đồ vườn, thời tiết, cách đếm từng con số | Sửa Tổng quan, Thời tiết, bản đồ |
| [knowledge/nhat-ky-canh-tac.md](knowledge/nhat-ky-canh-tac.md) | Nhật ký canh tác: tự trừ kho, ngày cách ly thuốc | Sửa nhật ký, làm lịch việc |
| [knowledge/kho-vat-tu.md](knowledge/kho-vat-tu.md) | Kho: nhập, xuất, sổ kho, báo sắp hết, cách tính tiền hàng | Sửa Kho, làm nhật ký canh tác, Chi phí |
| [knowledge/chi-phi-tai-chinh.md](knowledge/chi-phi-tai-chinh.md) | Chi phí, Nhân công, Vật tư, Tài chính: cấu trúc, quyền cổ đông, file Excel | Sửa menu Chi phí, Tài chính |
| [knowledge/thu-vien.md](knowledge/thu-vien.md) | Thư viện: bệnh, phòng bệnh, chăm sóc theo năm, "Vườn mình đã làm", nguồn | Thêm bệnh, thêm ảnh, sửa cách chữa |
| [knowledge/sau-benh.md](knowledge/sau-benh.md) | Sâu bệnh: chụp, AI đoán, cách xử lý, ghi kết quả | Sửa thẻ Sâu bệnh, nối AI |
| [knowledge/doi-va-lo.md](knowledge/doi-va-lo.md) | Đồi, lô ngầm, luật ẩn thay vì xóa | Sửa màn hình Đồi canh tác, thêm bảng nối tới `plots` |
| [knowledge/cam-nang.md](knowledge/cam-nang.md) | Cẩm nang: việc theo giai đoạn cây của từng đồi, hỏi AI | Sửa Cẩm nang, gợi ý việc, câu dặn AI |
| [knowledge/su-co.md](knowledge/su-co.md) | Sự cố: báo, xử lý, mở lại, tin tự hiện trên điện thoại | Sửa menu Sự cố |
| [knowledge/noi-ai.md](knowledge/noi-ai.md) | Nói AI, đọc hóa đơn, đọc nhãn thuốc, chọn model Gemini, cách bật | Sửa hoặc thêm phần dùng AI |
| [knowledge/ai-workflow.md](knowledge/ai-workflow.md) | Cấu trúc `.agents/`, cách Claude/Codex/Antigravity dùng chung rule/skill, quy trình docx/test/debug/archify | Sửa rule/skill, thêm agent mới, onboard dev |
| [knowledge/_TEMPLATE.md](knowledge/_TEMPLATE.md) | Mẫu tài liệu feature/module | Viết tài liệu mới |

## `debug/`: nhật ký bug

| File | Lỗi | Ngày |
|---|---|---|
| [debug/_TEMPLATE.md](debug/_TEMPLATE.md) | Mẫu ghi bug | — |
| [debug/2026-12-27-loi-may-chu-chan-gui-lai-form.md](debug/2026-12-27-loi-may-chu-chan-gui-lai-form.md) | Mất sóng một lần thì bấm Lưu lại không gửi | 2026-12-27 |
| [debug/2026-12-27-database-trong-khong-build-duoc-be.md](debug/2026-12-27-database-trong-khong-build-duoc-be.md) | Máy mới, database trống thì `cargo run` không build được | 2026-12-27 |

## `archify/`: sơ đồ

| File | Sơ đồ | Liên quan |
|---|---|---|
| [archify/ai-workflow.svg](archify/ai-workflow.svg) · [HTML](archify/ai-workflow.html) | Luồng AI workflow: rule → skill → code → test → docx | `knowledge/ai-workflow.md` |
| [archify/viec-khoan.html](archify/viec-khoan.html) | Trạng thái việc khoán: chưa xong, chưa thanh toán, đã thanh toán | `knowledge/viec-khoan.md` |
