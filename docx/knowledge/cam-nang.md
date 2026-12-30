# Cẩm nang

**Liên quan:** `frontend/src/app/app-core/farm/guides/`, `backend/src/modules/farm/guides/`, `backend/migrations/20261228150000_create_guides.sql`, `frontend/e2e/farm-guides.spec.ts`, `backend/tests/farm_guides.rs`, `backend/tests/farm_guides_advice.rs`, `backend/migrations/20261230100000_create_guide_weekly_advices.sql`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Nhắc việc theo giai đoạn của cây. Mỗi đồi chọn một giai đoạn, bấm một việc là giao luôn. Luật ở mục 5 của [logic.md](logic.md).

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `get-list/` | Từng đồi đang ở giai đoạn nào, việc nào đã làm, đã giao |
| `stage/` | Chọn giai đoạn cho một đồi |
| `process/` | Thêm, sửa, xóa việc trong một giai đoạn |
| `guides.view.ts` | Gom việc theo đồi để hiện |
| `module/ask-box/` | Ô hỏi AI và câu trả lời từng đồi |
| `advice.view.ts` | Chữ hiện cho từng tình trạng của câu trả lời |
| BE `guides/advice/service.rs` | Gom số liệu gửi đi, theo quyền của người hỏi |
| BE `guides/advice/prompt.rs` | Câu dặn AI |
| BE `guides/advice/read.rs` | Kiểm câu trả lời: nguồn, tên thuốc, liều, ngày |
| BE `guides/advice/schedule.rs` | Chạy nền, 30 phút xem một lần, sáng thứ Hai thì soạn gợi ý |

## 3. Giai đoạn theo tuổi cây (29/12/2026)

- View `hill_current_stages` là nơi duy nhất quyết định đồi đang ở giai đoạn nào. Cẩm nang và gợi ý ở Tổng quan đều đọc view này, đừng đọc thẳng `hill_stages` (bảng này chỉ là lựa chọn của người dùng).
- Hàm `tree_age_months` ở DB tính số tháng tuổi. Khoảng tuổi của từng giai đoạn nằm ở `guide_stages.from_month`, `to_month`.
- `isByAge`: giai đoạn do app chọn. Màn hình `stage/` khi đó chỉ cho chọn giai đoạn của tuổi đó và các giai đoạn cho trái.

## 4. Lưu ý cho người sau

- **Hỏi AI (30/12/2026):** `GET/POST /api/farm/guides/advice`, quyền Xem của `farm.guides`. Luật ở mục 5 của [logic.md](logic.md). **Chưa thử với Gemini thật**, test dùng máy chủ giả.
- **Nhật ký 12 tháng (30/12/2026):** hỏi được cả chuyện đã làm (`answered`, không có nút Giao việc). Ngày AI nhắc mà máy chủ không gửi thì câu đó bị bỏ (`has_known_dates`).
- Người không có quyền Nhật ký hỏi thì không gửi nhật ký, màn hình ghi rõ (`isLogHidden`). Gợi ý sáng thứ Hai soạn với đủ số liệu, ai xem được Cẩm nang đều đọc được.
- AI trả lời bằng số thứ tự của đồi và việc, máy chủ đổi lại thành tên thật. Thêm số liệu gửi AI thì sửa `prompt.rs` và thêm vào test `sends_farm_facts_but_no_names_notes_or_money`.
- Lọc tên thuốc theo tên thuốc trong Kho và bảng `moa_ingredients`. Thuốc không nằm ở hai chỗ này thì chỉ còn câu dặn AI chặn.
- Máy chủ tắt cả ngày thứ Hai thì tuần đó không có gợi ý. Mới điền khóa thì chạy lại máy chủ.
- Model của phần này chọn ở Cài đặt, Model AI (`advice`).

- Danh sách việc có sẵn là bản nháp Claude viết theo tài liệu khuyến nông, **chờ Hy duyệt**. Không ghi liều lượng.
- Ý tưởng lấy từ app farm-diary (giấy phép GPL-3.0): chỉ lấy ý, không chép code hay nội dung.
- Khối "Nên làm lúc này" ở Tổng quan điện thoại gọi `guides::service::suggestions`.

## 5. Nguồn của các mục cây con (Hy duyệt đưa vào app 29/12/2026)

Xem ngày 29/12/2026. Viết lại bằng lời của mình.

| Mã | Nguồn | Độ tin cậy |
| --- | --- | --- |
| A | [Sổ tay canh tác sầu riêng VietGAP, Cục Trồng trọt và GIZ](https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/STHDKT%20canh%20tac%20sau%20rieng.pdf), đăng ở Khuyến nông Lâm Đồng | Chính thức |
| B | [Quy trình TBKT 01-114:2021/BVTV, Cục Bảo vệ thực vật](https://ppd.gov.vn/FileUpload/Documents/P.%20Ke%20hoach/TBKT/21.12.25_%20Quy%20tr%C3%ACnh%20QLSB%20sau%20rieng-revised%203.pdf), làm ở Đắk Lắk | Chính thức |
| C | [Báo Nông nghiệp và Môi trường, 27/07/2023](https://nongnghiepmoitruong.vn/quy-trinh-trong-va-cham-soc-cay-sau-rieng-d357470.html) | Nội dung do công ty phân bón Sitto cung cấp |
| D | [agri.vn, 23/08/2023](https://agri.vn/huong-dan-cham-soc-cay-sau-rieng-hoan-chinh-tu-cay-con-den-khi-thu-hoach-cham-soc-cay-con) | Thấp, chỉ dùng để ghi chỗ khác nhau |
| E | [Báo Dân Việt, 04/06/2023](https://danviet.vn/trong-giong-sau-rieng-kho-tinh-vi-sao-nhung-nam-dau-phai-ngat-bo-het-hoa-cay-cao-4m-la-cam-ngon-20230604160041955-d1098061.html): nhà vườn 1.200 cây giống Monthong ở Bảo Lâm, Lâm Đồng, trồng 2017 | Kinh nghiệm một vườn |

| Mục | Năm | Nguồn |
| --- | --- | --- |
| Cắm cọc, che bóng | 1 | A trang 20, C |
| Tủ gốc giữ ẩm | 1, 2, 3 | C |
| Tưới mùa khô | 2, 3, 4 | A trang 25 |
| Làm cỏ | 1 đến 4 | B trang 3 (nói chung, không chia theo năm) |
| Ngắt hoa ra sớm | 2, 3, 4 | E |
| Kiểm tra rầy nhảy | 1 đến 4 | B trang 2 (nói chung) |
| Cắt cành khô, cành bệnh (ghi chung vào mục tỉa cành) | 1 đến 4 | B trang 2 (nói chung) |

- **Khác nhau về tạo tán:** A làm từ năm 1; C làm từ năm 2; D năm 1 và 2 chỉ tỉa nhẹ.
- **Khác nhau về NPK năm 4:** A 4 lần; C 4 đến 5 lần.
- **Khác nhau về cỏ:** B làm cỏ thường xuyên; E để cỏ mọc, cắt sát đất, ủ vào gốc.
- **Mốc tuổi:** A trang 21 xếp năm 1 đến 4 là cây con, từ 5 tuổi là cây kinh doanh. Trang 17 và 18: tùy giống, có giống cho trái từ năm 4, Dona sau 4 đến 5 năm.
- **Đừng thêm việc thứ hai cùng loại tỉa cành, tưới, làm cỏ vào một giai đoạn:** nhật ký không ghi rõ tên sẽ không được tính là đã làm.
- **Bỏ hoa, trái đầu:** mới có E (ngắt hết hoa năm 1 đến 4, năm 5 để 1 đến 2 trái một cây). Chưa thấy cơ quan nhà nước nói tới.
