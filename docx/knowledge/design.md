# Luật thiết kế giao diện

**Liên quan:** `frontend/src/styles.scss`, `frontend/src/app/app-core/app-core.*`, `frontend/src/app/shared/`, `frontend/e2e/app-core.spec.ts`
**Cập nhật:** 2026-12-30

> Mọi luật giao diện gom ở đây (Hy dặn 29/12/2026). Thiết kế xong một phần thì ghi luật mới vào file này trong cùng lần sửa.
> Luật nghiệp vụ ở [logic.md](logic.md), cách tính tiền ở [finance.md](finance.md), tên từng khối CSS ở [frontend-khung.md](frontend-khung.md).
> Ghi rõ luật nào **Hy chốt**, luật nào **chờ Hy duyệt**. Chỉ luật đã chốt mới làm vào app.

## 1. Cách làm

1. Làm **bản mẫu** trước, Hy duyệt rồi mới đưa vào app.
2. Hy đổi ý thì sửa bản mẫu trước, app giữ nguyên.
3. Bản mẫu chỉ dùng tên và số tiền ví dụ.
4. **Mọi màn trong bản mẫu dùng chung một khung với app:** cùng bề rộng menu, logo, thứ tự mục, cỡ chữ, cùng cách co theo cửa sổ. Không trộn màn là ảnh chụp tự co với màn thật giữ nguyên cỡ, vì chuyển màn sẽ thấy khung nhảy (Hy báo 29/12/2026).
5. Nút hoặc dòng chỉ dành cho bản mẫu (ví dụ "Xem như Hy, Tổ trưởng") không được đẩy khung app lệch đi.

## 2. Khung chung

| | Điện thoại (dưới 48rem) | Máy tính bảng (từ 48rem) | Máy tính (từ 64rem) |
|---|---|---|---|
| Menu | Viên thuốc nổi ở đáy, 4 nút: Tổng quan, Đồi, Chấm công, Thêm | Cột trái, biểu tượng trên, chữ nhỏ dưới | Cột trái rộng 13rem, biểu tượng và chữ nằm ngang |
| Mục còn lại | Trong trang Thêm | Trong cột trái | Trong cột trái |
| Nói AI | Nút xanh nổi góc phải dưới | Nút xanh cuối cột trái, trên Cài đặt | Như máy tính bảng |

- Khung **đứng yên** khi chuyển màn: chỉ phần nội dung đổi. Cột trái không cuộn theo trang.
- Thứ tự menu: Tổng quan, Đồi canh tác, Kho, Chấm công, Chi phí, Tài chính, Sự cố, AI Sâu bệnh. Nói AI là nút riêng, không phải mục menu.
- Các màn cùng một mảng chuyển bằng **thẻ viên thuốc** ở đầu trang, trên tiêu đề. Thẻ đang mở tô xanh đậm.
- Không thêm lại: nút dấu cộng ở menu điện thoại, biểu đồ số người mỗi ngày trên Tổng quan (Hy đã cho bỏ).
- Mỗi màn phải có bố cục cho cả ba cỡ, không được tràn ngang.

## 3. App trên điện thoại

Dùng ngoài vườn: trời nắng, sóng yếu, bấm một tay.

**Khung**

- App là trang web **thêm ra màn hình chính** (PWA), không phải app trên App Store. iPhone cần iOS 16.4 trở lên và phải mở từ màn hình chính mới nhận được tin báo.
- Menu nổi ở đáy, viên thuốc trắng, đúng 4 nút: **Tổng quan, Đồi, Chấm công, Thêm**. Nút đang mở là viên thuốc xanh đậm, biểu tượng và chữ nằm ngang. Các nút khác biểu tượng trên, chữ dưới.
- Kho, Chi phí, Tài chính, Sự cố, AI Sâu bệnh, Cài đặt nằm trong trang **Thêm**. Đang ở các mục đó thì nút Thêm sáng.
- Nói AI là nút xanh nổi góc phải, ngay trên menu. Chỉ hiện ở trang xem, không hiện ở form để khỏi che nút Lưu, và không được che dòng cuối.
- Không hiện dòng tên app ở đầu trang, để nội dung lên sát đầu màn hình. Chừa phần tai thỏ và vạch vuốt đáy của iPhone.

**Bố cục**

- Một cột, vuốt dọc. Kiểm tra từ bề rộng **360px**, không được tràn ngang.
- Thẻ chuyển màn nằm trên **một hàng**, hẹp quá thì vuốt ngang, không rớt xuống hai hàng.
- Bảng nhiều cột trên máy tính đổi thành mỗi dòng một thẻ: tên và số tiền ở trên, các nút xuống hàng dưới.
- Form còn một cột. Hai ô ngắn (ví dụ từ ngày, tới ngày) được nằm cạnh nhau nếu đủ chỗ.
- Tổng quan có phần đầu riêng cho điện thoại: ngày và thời tiết, 3 con số (người hôm nay, việc trễ hạn, vật tư sắp hết), mỗi đồi một dòng, việc nên làm lúc này.

**Chạm và nhập**

- Nút, thẻ, ô nhập cao từ **48px**. Nút menu rộng từ 48px.
- Chữ trong ô nhập từ **16px**, nhỏ hơn thì iPhone tự phóng to trang khi bấm vào.
- Ô tiền và khối lượng mở bàn phím số. Ngày dùng ô chọn ngày của điện thoại.
- Không có thao tác nào chỉ làm được bằng cách rê chuột.
- Ảnh: cho chụp luôn hoặc chọn ảnh có sẵn, app tự thu nhỏ trước khi gửi.

**Sóng yếu**

- Vào làm và về bấm được khi **mất sóng**, app giữ lại và tự gửi khi có mạng. Màn hình phải báo còn lượt chưa gửi.
- Phần khác mất sóng thì báo lỗi, giữ nguyên chữ đã nhập để bấm Lưu lại, và không ghi trùng.

**Khi làm màn mới**

- Bản mẫu phải có **cả bản máy tính và bản điện thoại**, Hy xem cả hai rồi mới duyệt.
- Bản điện thoại không bỏ bớt việc so với máy tính, chỉ xếp lại.

## 4. Màu, chữ, khối

- Nền sáng: nền trang xám nhạt, thẻ trắng viền mảnh, góc bo lớn. Xanh lá đậm cho nút chính và mục đang chọn.
- Màu chỉ lấy từ biến `--color-...` trong `styles.scss`, không ghi mã màu trong component.
- Màu tình trạng **luôn đi kèm chữ**, không để người xem đoán theo màu.
- Màu từng phần của tổng chi phí giữ cố định: Tiền khoán xanh lá, Lương xanh dương, Vật tư cam, Chi phí khác tím.
- Font Be Vietnam Pro. Bốn cỡ chữ: `--text-hero` (con số chính), `--text-number`, `--text-item`, `--text-note`. Không tự đặt cỡ khác.
- Chữ to nhỏ rõ ràng: con số quan trọng to nhất, dòng giải thích nhỏ và nhạt.

## 5. Nút và form

- Mắt đọc từ trái qua phải rồi xuống dưới (Hy chốt 27/12/2026): tiêu đề góc trái trên, nút thêm góc phải trên, Hủy rồi Lưu ở góc phải dưới.
- Mỗi khối chỉ **một** nút chính nền đậm. Nút xóa nằm bên trái, xa nút Lưu, và phải hỏi lại.
- Nút cao 48px trên điện thoại và máy tính bảng, 40px khi dùng chuột trên máy tính, nút trong dòng của bảng 34px.
- Trả tiền phải hỏi lại, hiện rõ trả cho ai và bao nhiêu.
- Form tiền có **ghi chú tránh nhập trùng**: chữ nhỏ, nghiêng, nhạt (`.tip`), nói rõ khoản nào app đã tự tính (Hy dặn 29/12/2026).

## 6. Danh sách

- Máy tính: dạng bảng, có hàng tên cột, các cột thẳng nhau. Không xếp mỗi dòng thành một thẻ rời.
- Điện thoại: mỗi dòng thành một thẻ, xem mục 3.
- Đang bấm thì thứ tự dòng không được nhảy.
- Danh sách trống thì ghi rõ là chưa có gì (`shared/empty-state/`).

## 7. Chữ trên màn hình

- Tiếng Việt, câu ngắn, từ người làm vườn hay dùng. Đặt trong `shared/i18n/vi.ts`.
- Nút ghi đúng việc sẽ xảy ra: "Vào làm", "Xong việc", "Trả tiền".
- Phần AI trả lời phải phân biệt được với Cẩm nang và ghi rõ là chưa kiểm chứng (Hy chốt 29/12/2026).

## 8. Từng màn đã chốt

| Màn | Luật | Hy chốt |
|---|---|---|
| Tài chính | Ba thẻ: Tổng quan, Sổ ghi, Nợ. Sổ ghi xếp theo ngày như nhật ký | 29/12/2026 |
| AI Sâu bệnh | Hai thẻ: Cẩm nang mở trước, rồi Sâu bệnh | 29/12/2026 |
| Tổng quan | Nền bản đồ chọn ảnh vệ tinh hoặc hình vẽ | 29/12/2026 |

## 9. Chấm công và Chi phí: hướng mới, CHƯA vào app

Hy đã nói hướng làm ngày 29/12/2026, **bản mẫu còn đang sửa, chờ Hy duyệt**. App vẫn theo cách cũ.

**Ý Hy đã nói:**

- Tiền lương và tiền khoán nằm ở mục **Chi phí**, không nằm ở Chấm công.
- Thợ khoán tính theo **cả việc**: chọn từ ngày, tới ngày và số tiền khoán.
- Chỉ cần biết ba điều: đã vào làm chưa, đã xong chưa, có **quá hạn** không. Không cần biết thợ đã về hay chưa.

**Đề xuất trong bản mẫu, chờ Hy duyệt:**

- Điện thoại: Chi phí mở từ trang Thêm. Trong mỗi dòng thợ, nút nằm dưới tên, bên phải.
- Chấm công còn một trang. Chi phí có ba thẻ: Chi phí, Tiền công, Vật tư.
- Thợ khoán bỏ nút "Về". Tổ trưởng không thấy tiền.
- "Ứng trước hoặc trả bớt" đổi tên thành "Đưa trước" cho dễ hiểu.

Duyệt xong thì chuyển các dòng này lên mục 8 và ghi ngày chốt.
