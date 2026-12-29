# Luật thiết kế giao diện

**Liên quan:** `frontend/src/styles.scss`, `frontend/src/app/app-core/app-core.*`, `frontend/src/app/shared/`, `frontend/e2e/app-core.spec.ts`
**Cập nhật:** 2026-12-30

> Mọi luật về **nhìn thế nào, bấm thế nào**, máy tính và điện thoại, gom ở đây (Hy dặn 30/12/2026). Đọc trước khi thêm hoặc sửa màn hình.
> Thiết kế xong một phần thì ghi luật mới vào file này trong cùng lần sửa.
> Luật nghiệp vụ ở [logic.md](logic.md), cách tính tiền ở [finance.md](finance.md), tên từng khối CSS ở [frontend-khung.md](frontend-khung.md).
> Ghi rõ luật nào **Hy chốt**, luật nào **chờ Hy duyệt**. Chỉ luật đã chốt mới làm vào app.

## 1. Cách làm với Hy

1. Làm **bản mẫu** trước, Hy duyệt rồi mới đưa vào app. Hy đổi ý thì sửa bản mẫu trước, app giữ nguyên. Chưa duyệt thì không đẩy GitHub.
   - Trước mỗi lần đẩy lên app, cập nhật **Bản mẫu Tổng quan vườn sầu riêng** cho đủ mọi màn mới nhất, để Hy xem **tổng thể**. Hy duyệt rồi mới được đẩy lên app (Hy dặn 30/12/2026).
2. Bản mẫu có **cả bản máy tính và bản điện thoại**. Gửi ảnh cả hai cho Hy xem.
3. Bản mẫu chỉ dùng tên và số tiền ví dụ.
4. **Mọi màn trong bản mẫu dùng chung một khung với app:** cùng bề rộng menu, logo, thứ tự mục, cỡ chữ, lề, cùng cách co theo cửa sổ. Không trộn màn là ảnh chụp tự co với màn thật giữ nguyên cỡ, vì chuyển màn sẽ thấy khung nhảy (Hy báo 30/12/2026).
5. Nút chỉ dành cho bản mẫu (ví dụ "Xem như Hy, Tổ trưởng") không được đẩy khung app lệch đi.
6. Vườn nhỏ, ít người dùng: **đơn giản, ít nút, ít thẻ**. Không thêm phần Hy không hỏi. Tham khảo mẫu người khác thì không chép giống hết.

## 2. Khung chung

| | Điện thoại (dưới 48rem) | Máy tính bảng (từ 48rem) | Máy tính (từ 64rem) |
|---|---|---|---|
| Menu | Viên thuốc nổi ở đáy, 4 nút | Cột trái, biểu tượng trên, chữ nhỏ dưới | Cột trái rộng 13rem (208px), biểu tượng và chữ nằm ngang |
| Mục còn lại | Trong trang Thêm | Trong cột trái | Trong cột trái |
| Nói AI | Nút xanh nổi góc phải dưới | Nút xanh cuối cột trái, trên Cài đặt | Như máy tính bảng |
| Lề nội dung (trên, hai bên) | 12px, 16px | 20px, 20px | 20px, 24px |

- Khung **đứng yên** khi chuyển màn, chỉ phần nội dung đổi. Cột trái không cuộn theo trang.
- Thứ tự menu: Tổng quan, Đồi canh tác, Kho, Chấm công, Chi phí, Tài chính, Sự cố, AI Cẩm nang. Nói AI là nút riêng, không phải mục menu.
- Thứ tự một trang từ trên xuống: **thẻ chuyển màn → tiêu đề và nút chính bên phải → chọn kỳ → khối tổng → bộ lọc → danh sách**. Thiếu phần nào thì bỏ qua, không đổi thứ tự.
- Các màn cùng một mảng chuyển bằng **thẻ viên thuốc**. Thẻ đang mở tô xanh đậm.
- Mỗi màn phải có bố cục cho cả ba cỡ, không được tràn ngang.
- Không thêm lại những thứ Hy đã cho bỏ: nút dấu cộng ở menu điện thoại; trên Tổng quan là biểu đồ số người mỗi ngày, Nhật ký canh tác, nút Thêm người; âm lịch; chữ "lô".

## 3. App trên điện thoại

Dùng ngoài vườn: trời nắng, sóng yếu, bấm một tay. Hy mở điện thoại chủ yếu để **xem tình hình vườn**.

**Khung**

- App là trang web **thêm ra màn hình chính** (PWA), không phải app trên App Store. iPhone cần iOS 16.4 trở lên và phải mở từ màn hình chính mới nhận được tin báo.
- Menu đáy đúng 4 nút: **Tổng quan, Đồi, Chấm công, Thêm**. Nút đang mở là viên thuốc xanh đậm, biểu tượng và chữ nằm ngang. Các nút khác biểu tượng trên, chữ dưới.
- Trang **Thêm** chứa Kho, Chi phí, Tài chính, Sự cố, AI Cẩm nang, Thời tiết, Cài đặt. Mỗi mục một thẻ: biểu tượng màu, tên, một câu ngắn nói trong đó có gì. Đang ở các mục đó thì nút Thêm sáng.
- Nói AI nổi góc phải, ngay trên menu. Chỉ hiện ở trang xem, không hiện ở form để khỏi che nút Lưu. Cuối trang chừa 80px để không che dòng cuối.
- Không hiện dòng tên app ở đầu trang. Chừa phần tai thỏ và vạch vuốt đáy của iPhone (`env(safe-area-inset-...)`).

**Bố cục**

- Một cột, vuốt dọc. Kiểm tra từ bề rộng **360px**. Chữ dài thì xuống dòng, không cắt mất số tiền.
- Thẻ chuyển màn nằm trên **một hàng**, hẹp quá thì vuốt ngang. Bộ lọc thì tự xuống dòng.
- Bảng nhiều cột đổi thành mỗi dòng một thẻ: tên ở trên, dòng phụ ở dưới, số tiền và nút xuống hàng dưới, bên phải.
- Form còn một cột. Hai ô ngắn (ví dụ từ ngày, đến ngày) được nằm cạnh nhau nếu đủ chỗ.

**Tổng quan, theo thứ tự**

1. Tiêu đề và 3 nút mở pop-up: Thông báo, Lịch sử, Cài đặt.
2. Ngày to và thời tiết. Bấm thời tiết thì mở trang Thời tiết.
3. Ba con số bấm được: Người làm, Việc trễ, Sắp hết hàng.
4. Mỗi đồi một dòng: vạch màu, ai đang làm gì, nhãn tình trạng.
5. Nên làm lúc này, có nút Giao việc.
6. Bản đồ và các khối còn lại. Hàng thẻ số của máy tính ẩn đi, tránh hiện hai lần.

**Chạm và nhập**

- Nút, thẻ, ô nhập cao từ **48px**, kể cả nút trong từng dòng. Nút menu rộng từ 48px.
- Chữ trong ô nhập từ **16px**, nhỏ hơn thì iPhone tự phóng to trang khi bấm vào.
- Ô tiền và khối lượng mở bàn phím số. Ngày dùng ô chọn ngày của điện thoại.
- Không có thao tác nào chỉ làm được bằng cách rê chuột.
- Ảnh: cho chụp luôn hoặc chọn ảnh có sẵn, app tự thu nhỏ trước khi gửi.

**Sóng yếu**

- Chấm công bấm được khi **mất sóng**, app giữ lại và tự gửi khi có mạng. Màn hình phải báo còn lượt chưa gửi.
- Phần khác mất sóng thì báo lỗi, giữ nguyên chữ đã nhập để bấm Lưu lại, và không ghi trùng.

**Khi làm màn mới:** bản điện thoại không bỏ bớt việc so với máy tính, chỉ xếp lại.

## 4. Màu, chữ, khối

- Nền sáng: nền trang xám nhạt, thẻ trắng viền mảnh, góc bo lớn. Không làm nền tối. Xanh lá đậm cho nút chính và mục đang chọn.
- Màu chỉ lấy từ biến `--color-...` trong `styles.scss`, không ghi mã màu trong component.
- Đỏ cho trễ hạn, quá hạn và tổng tiền chi. Vàng cho việc cần chú ý. Màu **luôn đi kèm chữ**.
- Màu từng phần của tổng chi phí giữ cố định: Tiền khoán xanh lá, Lương xanh dương, Vật tư cam, Chi phí khác tím.
- Font Be Vietnam Pro. Bốn cỡ chữ: `--text-hero` (con số chính), `--text-number`, `--text-item`, `--text-note`. Không tự đặt cỡ khác.
- Chữ to nhỏ rõ ràng: con số quan trọng to nhất, dòng giải thích nhỏ và nhạt.

## 5. Nút và form

- Mắt đọc từ trái qua phải rồi xuống dưới (Hy chốt 27/12/2026): tiêu đề góc trái trên, nút thêm góc phải trên, Hủy rồi Lưu ở góc phải dưới.
- Thẻ và bộ lọc kiểu **viên thuốc**. Chỗ bấm được phải nhìn ra là nút, không để chữ trơn.
- Mỗi khối chỉ **một** nút chính nền đậm. Mỗi dòng một nút cho việc cần làm tiếp, việc ít dùng nằm trong nút **…**.
- Nút xóa nằm bên trái, xa nút Lưu, và phải hỏi lại. Trả tiền cũng hỏi lại, hiện rõ trả cho ai và bao nhiêu.
- Nút cao 48px trên điện thoại và máy tính bảng, 40px khi dùng chuột trên máy tính, nút trong dòng của bảng 34px.
- Form tiền có **ghi chú tránh nhập trùng**: chữ nhỏ, nghiêng, nhạt (`.tip`), nói rõ khoản nào app đã tự tính (Hy dặn 29/12/2026).

## 6. Danh sách

- Máy tính: dạng bảng, có hàng tên cột, các cột thẳng nhau. Không xếp mỗi dòng thành một thẻ rời.
- Điện thoại: mỗi dòng thành một thẻ, xem mục 3.
- Đang bấm thì thứ tự dòng không được nhảy.
- Danh sách trống thì ghi rõ là chưa có gì (`shared/empty-state/`).

## 7. Chữ trên màn hình

- Tiếng Việt, câu ngắn, từ người làm vườn hay dùng, không dùng chữ kế toán. Đặt trong `shared/i18n/vi.ts`.
- Nút ghi đúng việc sẽ xảy ra: "Vào làm", "Xong việc", "Trả tiền".
- Phần AI trả lời phải phân biệt được với Cẩm nang và ghi rõ là chưa kiểm chứng (Hy chốt 29/12/2026).

## 8. Từng màn đã chốt

| Màn | Luật | Hy chốt |
|---|---|---|
| Tổng quan | Gọn. Nút Chỉ đường đè góc trên bên phải bản đồ. Thông báo, Lịch sử, Cài đặt là pop-up góc trên | 28/12/2026 |
| Tổng quan | Nền bản đồ chọn ảnh vệ tinh hoặc hình vẽ trong Cài đặt | 29/12/2026 |
| Tài chính | Ba thẻ: Tổng quan, Sổ ghi, Nợ. Sổ ghi xếp theo ngày như nhật ký. Khoản trả xong gấp lại | 29/12/2026 |
| AI Cẩm nang (trước là AI Sâu bệnh) | Hai thẻ: Cẩm nang mở trước, Sâu bệnh. Đầu Cẩm nang là một ô hỏi AI và ba câu bấm sẵn; bấm hỏi mới hiện câu trả lời, mỗi đồi một dòng, một nút Giao việc, có nút Đóng. Dưới đó là Cẩm nang từng đồi như cũ. Không lặp nút Hỏi AI ở từng dòng | 30/12/2026 |

## 9. Chấm công và Chi phí: hướng mới, CHƯA vào app

App vẫn theo cách cũ. Duyệt xong thì chuyển các dòng này lên mục 8, ghi ngày chốt và sửa `logic.md`.

### Ý Hy đã nói (30/12/2026)

- Tiền lương và tiền khoán nằm ở mục **Chi phí**, không nằm ở Chấm công.
- Thợ khoán tính theo **cả việc**: chọn từ ngày, đến ngày và số tiền khoán.
- Chỉ cần biết ba điều: đã vào làm chưa, đã xong chưa, có **quá hạn** không. Không cần biết thợ đã về hay chưa.
- **Một nút thêm** dùng cho cả thợ khoán lẫn người làm tháng, vì có lúc có người mới hoặc đổi người.

### Đề xuất trong bản mẫu, chờ Hy duyệt

**Chấm công:** một trang, không trả tiền ở đây.

- Người làm tháng ở trên: Cả ngày, Nửa ngày, Nghỉ. Bấm tên thì mở lịch tháng.
- Thợ khoán ở dưới, bỏ nút Về, Tất cả về, giờ vào, giờ về. Mỗi việc một nút tiếp theo: Vào làm, rồi Xong việc. Quá hạn nằm trên cùng.

| Tình trạng | Khi nào |
|---|---|
| Chưa vào làm | Chưa bấm Vào làm. Qua ngày hẹn thì ghi thêm trễ mấy ngày |
| Đang làm | Đã vào làm, còn hạn. Hiện "Hôm nay là ngày 2/3" |
| Quá hạn N ngày | Qua đến ngày mà chưa bấm Xong việc |
| Đã xong | Ghi đúng hạn, hoặc trễ mấy ngày |

**Nút "Thêm người":** mở ra chọn Thợ khoán (chọn sẵn, vì hay dùng nhất) hoặc Người làm tháng.

- Thợ khoán: tên, việc, đồi, từ ngày, đến ngày, tiền khoán. App hiện "Khoán 3 ngày" (tính cả ngày đầu và ngày cuối). Thợ đã từng làm thì bấm tên có sẵn.
- Người làm tháng: tên, công việc, lương tháng hay lương ngày, vào làm từ ngày, mức lương.
- Đổi người: nút **…** ở dòng người cũ, bấm **Nghỉ hẳn**, rồi Thêm người mới. Không xóa, ngày công và lương cũ còn nguyên, làm lại được.
- Tổ trưởng chỉ thêm được thợ khoán và không thấy tiền.
- Người lương tháng vào hoặc nghỉ hẳn giữa tháng (Hy chốt 30/12/2026, **chia theo số ngày**): lương tháng ÷ số ngày trong tháng × số ngày từ lúc vào tới lúc nghỉ, tính cả hai ngày đó. Làm tròn tới đồng. Ngày nghỉ lẻ trong thời gian đó vẫn không trừ. Tiền công ghi rõ, ví dụ "16/31 ngày, vào làm 16/12".

**Chi phí:** ba thẻ Chi phí, Tiền công, Vật tư. Trên điện thoại mở từ trang Thêm.

- **Tiền công** gộp Tiền khoán, Lương, Nhân công. Khối tổng "Cần trả" ở trên, bộ lọc Cần trả, Chưa có giá, Đang làm, Đã trả.
- Bảng trên máy tính: Người làm, Việc, Hạn (kèm trễ mấy ngày), Số tiền, nút trả.
- "Ứng trước hoặc trả bớt" đổi tên thành **Đưa trước**, bấm mới hiện ô nhập.
- Lương chỉ Hy thấy. Ai không có quyền Lương thì tổng Cần trả không gồm lương.
- Trễ hạn chỉ báo, app không tự trừ tiền.
- Chuyển menu nhưng giữ đường dẫn và mã quyền cũ (`labor/work-orders`, `labor/salaries`).
