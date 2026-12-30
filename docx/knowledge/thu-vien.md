# Thư viện sâu bệnh

**Liên quan:** `frontend/src/app/app-core/pests/library/`, `frontend/public/library/`, `frontend/e2e/pests-library.spec.ts`, `library.data.spec.ts`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Thẻ thứ ba của menu AI Cẩm nang, cạnh Sâu bệnh. Có sẵn ảnh mẫu lá, thân, rễ, trái, côn trùng trên cây sầu riêng, kèm dấu hiệu và cách chữa để so với cây ngoài vườn. Hy duyệt đưa vào app 30/12/2026.

## 2. Luồng

Không có bảng, không có API. Nội dung nằm trong `library.data.ts`, ảnh nằm trong `frontend/public/library/`. `get-list` lọc theo chỗ bị bệnh bằng `?part=`, `view/:id` hiện một bệnh. Chỉ để xem nên dùng chung quyền Xem của `pests.diagnoses`, không có mã quyền riêng.

## 3. Luật nội dung

- Chỉ ảnh chụp trên cây sầu riêng và có giấy phép cho dùng lại. Repo công khai nên **không** đưa ảnh từ báo, web bán thuốc, PDF của Cục.
- Dưới mỗi ảnh phải có tên tác giả, giấy phép, link gốc. Đó là điều kiện của CC BY, bỏ đi là vi phạm.
- Cách chữa phải có trong tài liệu và ghi số trang. Tài liệu không có thì ghi "hỏi kỹ sư", không tự viết.
- Chỉ ghi nhóm thuốc IRAC, FRAC (đổi từ hoạt chất trong tài liệu qua bảng `moa_ingredients`). Không ghi tên thuốc, không ghi liều.
- Câu "gọi kỹ sư" ở Nứt thân xì mủ là app thêm; con số 30% là của Cục Bảo vệ thực vật.

## 4. Nguồn

| Nguồn | Dùng cho |
|---|---|
| [Sổ tay canh tác sầu riêng, Cục Trồng trọt](https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/STHDKT%20canh%20tac%20sau%20rieng.pdf), trang 37 đến 51 | Dấu hiệu, cách chữa |
| [Quy trình TBKT 01-114:2021, Cục Bảo vệ thực vật](https://ppd.gov.vn/FileUpload/Documents/P.%20Ke%20hoach/TBKT/21.12.25_%20Quy%20tr%C3%ACnh%20QLSB%20sau%20rieng-revised%203.pdf) | Nứt thân xì mủ, héo ngọn, ngừng phun 15 ngày trước thu hoạch |
| [Tan Nguyen 2025](https://data.mendeley.com/datasets/mhjwyb5p48), CC BY 4.0 | Ảnh ở vườn Vĩnh Long |
| [Truong Nguyen Thanh và cộng sự 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12272783/), CC BY 4.0 | Ảnh bệnh lá |
| [Xing và cộng sự 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC13609522/), CC BY 4.0 | Ảnh thối rễ |
| [Pongpisutta và cộng sự 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10490359/), CC BY 4.0 | Ảnh khô cành |
| [Scanu và cộng sự 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8539753/), CC BY 4.0 | Ảnh loét thân |

Ảnh được cắt và thu nhỏ từ hình trong bài. Riêng Tan Nguyen: ảnh lấy từ bảng minh họa trong bài báo (bài ghi CC BY-NC), bộ ảnh gốc của cùng tác giả ghi CC BY 4.0. Vườn mình chỉ dùng nội bộ nên không vướng; nếu sau này bán app thì thay bằng ảnh tải từ bộ gốc.

## 5. Còn thiếu

Ảnh rầy nhảy, nhện đỏ, sâu đục thân, sâu đục trái, rễ khỏe, thân khỏe. Có ảnh thì bỏ file vào `frontend/public/library/` rồi thêm một dòng `photos`.
