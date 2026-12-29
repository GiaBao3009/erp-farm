# Sâu bệnh (menu AI Cẩm nang)

**Liên quan:** `frontend/src/app/app-core/pests/diagnoses/`, `backend/src/modules/pests/diagnoses/`, `backend/migrations/20261228110000_create_pest_diagnoses.sql`, `frontend/e2e/pests-diagnoses.spec.ts`, `backend/tests/pests_diagnoses.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Chụp lá, quả, thân cây có dấu hiệu lạ, lưu lại theo đồi để theo dõi. Sau này AI đoán tên bệnh.

## 2. Hy chốt ngày 28/12/2026

- Là thẻ thứ hai của menu cuối cùng, tên "AI Cẩm nang" (Hy đổi tên 30/12/2026, trước là "AI Sâu bệnh"). Có chụp ảnh và lịch sử, lọc theo thời gian.
- **Làm giao diện trước**, chưa chọn dịch vụ AI. App ghi rõ là chưa bật AI.
- Khi có AI: hiện tên bệnh nghi ngờ và cách kiểm tra lại, không gợi ý thuốc.

## 3. Luồng hoạt động

Chọn ảnh → trình duyệt thu nhỏ còn cạnh dài 1600px và một ảnh nhỏ 240px, đổi sang JPEG (`shrink-photo.ts`) → bấm Lưu → BE kiểm tra là JPEG, không quá 1,5 MB → lưu trong bảng `pest_diagnoses`.

Danh sách trả kèm ảnh nhỏ dạng base64. Ảnh lớn chỉ tải khi mở một dòng, qua API có kiểm tra quyền.

## 4. Lưu ý cho người sau

- Vẽ lại ảnh nên vị trí GPS và tên máy trong ảnh gốc bị bỏ. Đừng gửi thẳng file gốc.
- Ảnh nằm trong database. Mỗi ảnh vài trăm KB, gói Neon miễn phí 1 GB sẽ đầy dần. Chốt nơi lưu ảnh thì chuyển đi.
- Khóa của dịch vụ AI chỉ để trong `backend/.env`, BE gọi AI, không gọi từ FE.
- AI nhận diện sâu bệnh hay sai, nên kết quả phải ghi rõ là gợi ý và luôn kèm cách kiểm tra lại.
- iPhone chụp HEIC thì Safari đọc được. Máy khác không đọc được HEIC thì app báo chọn ảnh JPG hoặc PNG.
