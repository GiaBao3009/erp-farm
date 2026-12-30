# Thư viện sâu bệnh

**Liên quan:** `frontend/src/app/app-core/pests/library/`, `frontend/src/app/shared/pest-library/`, `frontend/public/library/`, `frontend/e2e/pests-library.spec.ts`, `library.data.spec.ts`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Thẻ thứ ba của menu AI Cẩm nang, cạnh Sâu bệnh. Có sẵn ảnh mẫu lá, thân, rễ, trái, côn trùng trên cây sầu riêng, kèm dấu hiệu và cách chữa để so với cây ngoài vườn. Hy duyệt đưa vào app 30/12/2026.

## 2. Luồng

Nội dung nằm trong FE, không có bảng. Bệnh và cách chữa ở `shared/pest-library/library.data.ts` vì Sâu bệnh cũng dùng, ảnh ở `frontend/public/library/`. Ba phần:

| Phần | Đường dẫn | Nội dung |
|---|---|---|
| Bệnh | `get-list?part=`, `view/:id` | 23 mục |
| Phòng bệnh | `prevention` | `prevention.data.ts` |
| Chăm sóc | `care?year=` | `care.data.ts`. Năm mở sẵn là `CURRENT_YEAR`, **sang năm phải đổi tay** |

"Vườn mình đã làm" lấy từ `GET /api/pests/diagnoses/successes`: những lần xử lý ở Sâu bệnh có kết quả Khỏi hoặc Có đỡ. Màn hình dùng chung quyền Xem của `pests.diagnoses`, không có mã quyền riêng.

## 3. Luật nội dung

- **Chỉ về cây sầu riêng** (Hy chốt 30/12/2026). Không lấy ảnh hay nội dung của cây khác, kể cả có ghi chú.
- Chỉ ảnh chụp trên cây sầu riêng và có giấy phép cho dùng lại. Repo công khai nên **không** đưa ảnh từ báo, web bán thuốc, PDF của Cục.
- Dưới mỗi ảnh phải có tên tác giả, giấy phép, link gốc. Đó là điều kiện của CC BY, bỏ đi là vi phạm.
- Cách chữa phải có trong tài liệu và ghi số trang. Tài liệu không có thì ghi "hỏi kỹ sư", không tự viết.
- Chỉ ghi nhóm thuốc IRAC, FRAC (đổi từ hoạt chất trong tài liệu qua bảng `moa_ingredients`). Không ghi tên thuốc, không ghi liều.
- Câu "gọi kỹ sư" ở Nứt thân xì mủ là app thêm; con số 30%, tiêm thân và cỡ thân 15 cm là của Cục Bảo vệ thực vật. Thuốc bôi và 5 đến 7 ngày theo Sổ tay; hai tài liệu khác nhau về khoảng cách tiêm (15 và 25 đến 30 ngày) nên app không ghi, để kỹ sư quyết.

## 4. Nguồn

| Nguồn | Dùng cho |
|---|---|
| [Sổ tay canh tác sầu riêng, Cục Trồng trọt](https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/STHDKT%20canh%20tac%20sau%20rieng.pdf), trang 37 đến 51 | Dấu hiệu, cách chữa |
| [Quy trình TBKT 01-114:2021, Cục Bảo vệ thực vật](https://ppd.gov.vn/FileUpload/Documents/P.%20Ke%20hoach/TBKT/21.12.25_%20Quy%20tr%C3%ACnh%20QLSB%20sau%20rieng-revised%203.pdf) | Nứt thân xì mủ, héo ngọn, ngừng phun 15 ngày trước thu hoạch |
| Tài liệu khác về phòng bệnh, chăm sóc | Danh sách và link ở `shared/pest-library/sources.ts` |
| [Tan Nguyen 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12670932/), CC BY-NC 4.0 | Ảnh ở vườn Vĩnh Long |
| [Truong Nguyen Thanh và cộng sự 2025](https://pmc.ncbi.nlm.nih.gov/articles/PMC12272783/), CC BY 4.0 | Ảnh bệnh lá |
| [Xing và cộng sự 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC13609522/), CC BY 4.0 | Ảnh thối rễ |
| [Pongpisutta và cộng sự 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10490359/), CC BY 4.0 | Ảnh khô cành |
| [Scanu và cộng sự 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8539753/), CC BY 4.0 | Ảnh loét thân |
| Tang, Chiu, Potijun, Thongkamngam (2025, 2026), Jiang, Chamsuk (2026), Husin (2018), Monarchatto | Ảnh thêm 30/12/2026. Tên, giấy phép, link gốc từng ảnh nằm cạnh ảnh trong `library.data.ts` |

Ảnh được cắt và thu nhỏ từ hình trong bài. Riêng ảnh Tan Nguyen lấy từ bài báo ghi CC BY-NC (không dùng để bán). [Bộ ảnh gốc](https://data.mendeley.com/datasets/mhjwyb5p48) của cùng tác giả ghi CC BY 4.0; nếu sau này bán app thì thay bằng ảnh từ bộ gốc.

## 5. Còn thiếu

Ảnh sâu đục thân và sâu đục trái, hoa, đang để "Chưa có ảnh". Có ảnh đúng giấy phép thì bỏ file vào `frontend/public/library/` rồi thêm một dòng `photos`.
