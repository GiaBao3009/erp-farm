# Sâu bệnh (menu AI Cẩm nang)

**Liên quan:** `frontend/src/app/app-core/pests/diagnoses/`, `backend/src/modules/pests/diagnoses/`, `backend/migrations/20261228110000_create_pest_diagnoses.sql`, `20261230110000_add_pest_guesses.sql`, `20261230120000_add_pest_results.sql`, `frontend/e2e/pests-diagnoses.spec.ts`, `backend/tests/pests_diagnoses.rs`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Chụp lá, quả, thân cây có dấu hiệu lạ, lưu lại theo đồi để theo dõi. AI nêu bệnh nghi ngờ, người ở vườn ghi bệnh thật.

## 2. Hy chốt ngày 28/12/2026

- Là thẻ thứ hai của menu cuối cùng, tên "AI Cẩm nang" (Hy đổi tên 30/12/2026, trước là "AI Sâu bệnh"). Có chụp ảnh và lịch sử, lọc theo thời gian.
- Dùng Gemini, chung khóa với Nói AI. Chưa có khóa thì app ghi rõ là chưa bật, vẫn lưu ảnh và ghi bệnh thật được.
- Khi có AI: hiện tên bệnh nghi ngờ và cách kiểm tra lại, không gợi ý thuốc. Cách xử lý chỉ hiện sau khi người ở vườn đã ghi bệnh thật.

Hy chốt thêm ngày 30/12/2026:

- AI đoán xong thì hỏi **Đúng, Sai, Chưa rõ**. Sai thì chọn bệnh thật. **Hy và quản lý vườn** bấm được: đó là quyền Sửa của màn hình này, nhóm quyền cũ phải tick thêm.
- Ảnh đã rõ bệnh được gửi kèm lần hỏi sau để AI so với vườn mình. Khi có vài trăm ảnh mới tính chuyện dạy AI riêng.

## 3. Luồng hoạt động

Chọn ảnh → trình duyệt thu nhỏ còn cạnh dài 1600px và một ảnh nhỏ 240px, đổi sang JPEG (`shrink-photo.ts`) → bấm Lưu → BE kiểm tra là JPEG, không quá 1,5 MB → lưu trong bảng `pest_diagnoses`.

Lưu xong, có khóa thì FE gọi `POST .../{id}/guesses` → BE gửi ảnh cần xem và tối đa 4 ảnh đã rõ bệnh (mỗi bệnh ảnh xác nhận gần nhất, `list_samples`) → ghi 1 đến 3 bệnh vào `pest_guesses`. Đã có câu trả lời thì không hỏi lại. AI lỗi thì ảnh vẫn còn, bấm Hỏi AI để hỏi lại.

Người ở vườn ghi bệnh thật qua `PUT .../{id}/disease`, `null` là chưa rõ. **AI đúng** khi bệnh nêu đầu tiên trùng bệnh thật, không kể hoa thường. Ghi sai thì bấm Sửa kết quả, bản cũ nằm trong `audit_logs`.

**Cách xử lý và kết quả (Hy duyệt 30/12/2026):** đã rõ bệnh và bệnh có trong Thư viện thì hiện `module/cure-box`: việc cần làm, nhóm thuốc, thuốc nào trong Kho thuộc nhóm đó (`GET .../{id}/medicines`), nút Giao việc điền sẵn. Rồi `module/outcome-box` ghi kết quả qua `PUT .../{id}/outcome`. Khỏi hoặc Có đỡ thì vào "Vườn mình đã làm" của Thư viện. Đổi tên bệnh thì máy chủ xóa kết quả, bản cũ còn trong `audit_logs`. Luồng ở mục 5 của [logic.md](logic.md).

Danh sách trả kèm ảnh nhỏ dạng base64. Ảnh lớn chỉ tải khi mở một dòng, qua API có kiểm tra quyền.

## 4. Lưu ý cho người sau

- Chỉ gửi ảnh cho Google, **không gửi** ghi chú, tên đồi, tên người chụp.
- Câu AI nhắc tên hoạt chất, tên thuốc trong Kho hoặc liều lượng thì bị bỏ (`has_medicine` trong `prompt.rs`). Thuốc lạ không có trong hai danh sách đó thì có thể lọt.
- Tên bệnh để chọn nằm ở `VI.pests.diseases` và `DISEASES` trong `prompt.rs`, sửa thì sửa cả hai.
- Xóa ảnh đã rõ bệnh thì AI mất một ảnh để so, màn hình hỏi lại riêng.
- Vẽ lại ảnh nên vị trí GPS và tên máy trong ảnh gốc bị bỏ. Đừng gửi thẳng file gốc.
- Ảnh nằm trong database. Mỗi ảnh vài trăm KB, gói Neon miễn phí 1 GB sẽ đầy dần. Chốt nơi lưu ảnh thì chuyển đi.
- Khóa của dịch vụ AI chỉ để trong `backend/.env`, BE gọi AI, không gọi từ FE.
- AI nhận diện sâu bệnh hay sai, nên kết quả phải ghi rõ là gợi ý và luôn kèm cách kiểm tra lại.
- iPhone chụp HEIC thì Safari đọc được. Máy khác không đọc được HEIC thì app báo chọn ảnh JPG hoặc PNG.
