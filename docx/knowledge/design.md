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
| Menu | Viên thuốc nổi ở đáy, 3 nút | Cột trái, biểu tượng trên, chữ nhỏ dưới | Cột trái rộng 13rem (208px), biểu tượng và chữ nằm ngang |
| Mục còn lại | Hàng biểu tượng ở Tổng quan | Trong cột trái | Trong cột trái |
| Nói AI | Nút tròn xanh ở giữa viên thuốc | Nút xanh ở đáy cột trái, luôn thấy khi cuộn | Như máy tính bảng |
| Lề nội dung (trên, hai bên) | 12px, 16px | 20px, 20px | 20px, 24px |

- Khung **đứng yên** khi chuyển màn, chỉ phần nội dung đổi. Cột trái không cuộn theo trang.
- Thứ tự menu: Tổng quan, Đồi canh tác, Kho, Chấm công, Chi phí, Tài chính, AI Cẩm nang. Sự cố là thẻ thứ hai trong Đồi canh tác (Các đồi, Sự cố kèm số chưa xử lý, Nhật ký), Hy dặn 30/12/2026. Nói AI là nút riêng, không phải mục menu.
- Thứ tự một trang từ trên xuống: **thẻ chuyển màn → tiêu đề và nút chính bên phải → chọn kỳ → khối tổng → bộ lọc → danh sách**. Thiếu phần nào thì bỏ qua, không đổi thứ tự.
- Các màn cùng một mảng chuyển bằng **thẻ viên thuốc**. Thẻ đang mở tô xanh đậm.
- Mỗi màn phải có bố cục cho cả ba cỡ, không được tràn ngang.
- Không thêm lại những thứ Hy đã cho bỏ: nút dấu cộng ở menu điện thoại; trên Tổng quan là biểu đồ số người mỗi ngày, Nhật ký canh tác, nút Thêm người; âm lịch; chữ "lô".

## 3. App trên điện thoại

Dùng ngoài vườn: trời nắng, sóng yếu, bấm một tay. Hy mở điện thoại chủ yếu để **xem tình hình vườn**.

**Khung**

- App là trang web **thêm ra màn hình chính** (PWA), không phải app trên App Store. iPhone cần iOS 16.4 trở lên và phải mở từ màn hình chính mới nhận được tin báo.
- Menu đáy đúng 3 nút (Hy chọn 30/12/2026): **Tổng quan, Nói AI, Chấm công**. Nói AI là nút tròn xanh đậm 70px ở giữa, nhô lên khỏi viên thuốc. Nút đang mở nền xanh nhạt, chữ xanh đậm.
- Không còn trang Thêm. Tổng quan có một hàng 5 biểu tượng: Đồi, Kho, Chi phí, Tài chính, AI Cẩm nang. Thời tiết mở từ thẻ thời tiết, Cài đặt mở từ nút góc trên. Đang ở các mục này thì nút Tổng quan sáng.
- Đầu trang Tổng quan (Hy dặn 30/12/2026): logo mầm cây, chữ "Quản lý vườn", ngày, ba nút tròn; nền trời xanh nhạt có đồi, cây và mặt trời, thời tiết nằm trong nền này trên MỘT dòng. Đầu trang cao tối đa khoảng 110px (Hy chê bản cao 186px là to, 30/12/2026). Hình trời đổi theo thời tiết thật (nắng, mây, mưa). Ba con số có biểu tượng ở góc phải.
- Bấm một đồi trên bản đồ: ngay dưới bản đồ hiện ai đang làm gì, nút Mở đồi và Giao việc. Đồi chưa canh tác không có Giao việc. Bấm Việc nên làm: mở phiếu giao việc điền sẵn đồi và việc.
- Việc trễ mở phần trễ hạn, Sắp hết hàng mở bộ lọc sắp hết. Người không có quyền Tổng quan: nút đầu của menu đáy vẫn là Thêm, để còn vào Cài đặt và đăng xuất.
- Tổng quan từ trên xuống: ngày, thời tiết, ba con số (Người làm, Việc trễ, Sắp hết hàng), hàng biểu tượng, bản đồ, Việc nên làm. Mỗi thứ chỉ có một chỗ (Hy dặn "hạn chế những mục trùng nhau"): không thêm lại danh sách từng đồi, biểu đồ người làm, việc cả vườn, vật tư sắp hết, tiền khoán chờ. Máy tính giữ nguyên.
- Cuối trang chừa 80px để menu đáy không che dòng cuối.
- Thông báo (máy tính và điện thoại) không có việc trễ và hàng sắp hết vì đã có ở Tổng quan (Hy chọn 30/12/2026). Còn: nợ tới hạn, sự cố chưa xử lý, việc hết hạn hôm nay, đồi đang cách ly. Số trên chuông chỉ đếm các mục này.
- Tên app chỉ hiện ở đầu trang Tổng quan. Chừa phần tai thỏ và vạch vuốt đáy của iPhone (`env(safe-area-inset-...)`).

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
- **Chữ không được tràn hay chạm viền ô** (Hy yêu cầu 30/12/2026). Chữ có dấu cách thì cho xuống dòng, không khóa một dòng bằng `nowrap` trong ô hẹp. Con số trong ô co theo bề rộng **thẻ** (`cqi`), không theo bề rộng màn hình. Thẻ quá hẹp thì mỗi số một hàng.
- Thử chữ bằng nội dung dài nhất có thể gặp, ở 360, 390, 1150, 1280px và cả ba cỡ chữ. Playwright tự dò chữ tràn khung (`horizontalOverflow` trong `e2e/session.ts`).
- Hết chỗ thì giảm số cột hoặc xuống dòng, không ép chữ vào một dòng. Nút chữ dài dùng `.button--wrap`.
- **Cỡ chữ: Nhỏ 90%, Vừa 100%, Lớn 115%** (Hy duyệt 30/12/2026). Chọn ở đầu pop-up Cài đặt, đổi cả app, nhớ riêng từng máy, mặc định Vừa. Đổi ở `font-size` của `html`, nên mọi cỡ chữ và khoảng cách phải dùng `rem`, không dùng `px`.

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
| Cài đặt | Không nằm ở cột trái. Mở bằng nút thứ ba trong viên thuốc góc phải trên, chỉ ở Tổng quan. Đáy cột trái chỉ còn Nói AI. Ai không xem được Tổng quan thì cột trái vẫn có Cài đặt | 30/12/2026 |
| Đồi canh tác | Thẻ đồi: số cây và tuổi cây là hai số to nhất, cạnh nhau. Diện tích, tháng trồng là chữ nhỏ cạnh tên đồi. Dưới là việc hôm nay, rồi một dòng nhật ký gần nhất. Không có nút Cẩm nang, tuổi cây không phải chỗ bấm | 30/12/2026 |
| Tài chính | Ba thẻ: Tổng quan, Sổ ghi, Nợ. Sổ ghi xếp theo ngày như nhật ký. Khoản trả xong gấp lại | 29/12/2026 |
| AI Cẩm nang (trước là AI Sâu bệnh) | Ba thẻ: Cẩm nang mở trước, Sâu bệnh, Thư viện. Đầu Cẩm nang là một ô hỏi AI và ba câu bấm sẵn; bấm hỏi mới hiện câu trả lời, mỗi đồi một dòng, một nút Giao việc, có nút Đóng. Dưới đó là Cẩm nang từng đồi như cũ. Không lặp nút Hỏi AI ở từng dòng | 30/12/2026 |
| Chấm công | Một trang, không trả tiền. Người làm tháng ở trên, thợ khoán ở dưới | 30/12/2026 |
| Chi phí | Ba thẻ: Chi phí, Tiền công, Vật tư. Lương và tiền khoán nằm ở Tiền công | 30/12/2026 |
| Thư viện | Ba phần: Bệnh, Phòng bệnh, Chăm sóc (năm 2 mở sẵn). Bệnh là lưới ảnh, bấm vào mở trang riêng. Máy tính 4 cột, ảnh trái chữ phải; điện thoại 2 cột, xếp dọc. Chưa có ảnh thì ghi rõ, không vẽ thay. Dưới ảnh có tên tác giả | 30/12/2026 |
| Sâu bệnh | Ảnh mở ra: AI nghi ngờ, cách kiểm tra, rồi hỏi Đúng, Sai, Chưa rõ. Nhãn từng ảnh: chờ kiểm tra vàng, AI đúng xanh lá, AI sai đỏ. Rõ bệnh thì hiện Cách xử lý, rồi Kết quả xử lý | 30/12/2026 |

### Chấm công (Hy chốt 30/12/2026)

- **Người làm tháng:** mỗi người một dòng, ba nút liền nhau Cả ngày, Nửa ngày, Nghỉ. Bấm tên thì mở lịch tháng ngay dưới dòng đó, bấm lại thì đóng.
- **Thợ khoán:** tên và nhãn tình trạng, việc và đồi, thanh hạn việc, dòng ngày. Mỗi dòng một nút tiếp theo: Vào làm, rồi Xong việc. Việc khác nằm trong nút **…**. Quá hạn đứng đầu.
- Nhãn: Chưa vào làm xám, Đang làm xanh dương, Quá hạn đỏ, Đã xong xanh lá. Tình trạng tính thế nào xem mục 5 của [logic.md](logic.md).
- **Một nút Thêm người** ở góc phải trên. Form mở ra có hai ô lớn: Thợ khoán (chọn sẵn), Người làm tháng. Tổ trưởng không thấy hai ô này.
- Đổi người: **…** → Nghỉ hẳn (hỏi lại), rồi Thêm người. Người đã nghỉ hẳn nằm thành viên thuốc dưới danh sách, bấm để làm lại.
- Điện thoại: nút xuống dòng dưới, nằm bên phải; số tiền đứng cạnh nút. Lịch tháng vẫn đủ 7 cột.

### Tiền công (Hy chốt 30/12/2026)

- Khối tổng Cần trả ở trên, tách Tiền khoán (xanh lá) và Lương (xanh dương). Bộ lọc: Cần trả, Chưa có giá, Đang làm, Đã trả.
- Máy tính: bảng Người làm, Việc, Hạn, Số tiền, nút trả. Điện thoại: mỗi dòng xếp dọc, số tiền và nút ở dòng cuối.
- Trả tiền, trả lương đều hỏi lại ngay dưới dòng đó, không mở cửa sổ khác.
- "Đưa trước" nằm trong nút **…**.
