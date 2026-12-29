# Ngữ cảnh và luồng logic của app

**Liên quan:** toàn bộ `backend/src/modules/`, `frontend/src/app/app-core/`
**Cập nhật:** 2026-12-29

> Đọc file này trước khi viết code nghiệp vụ. Đây là bản tóm tắt những gì Hy đã chốt và các phần nối với nhau ra sao. Chi tiết từng phần nằm ở file riêng ghi trong mục 6.
> Đổi một luật ở đây thì phải hỏi Hy trước, rồi sửa file này cùng lúc với code.

## 1. Ngữ cảnh

- Vườn sầu riêng khoảng 10 ha: 5 đồi, 1 nhà kho. Đồi 1 đến 4 đang trồng, đồi 5 còn là đất rừng. Chưa có trái nên chưa có doanh thu.
- Người dùng: Hy, 2 đến 3 người quản lý, tổ trưởng, cổ đông góp vốn. Thợ không đăng nhập.
- Hy muốn làm **nhỏ, đơn giản**. Chưa rõ thì hỏi, **không tự ý làm**.
- Dùng ngoài vườn: sóng yếu, trời nắng, nhiều người dùng điện thoại.
- Repo công khai: không ghi tên thật, số tiền thật, số điện thoại, tọa độ vườn vào code hay tài liệu.

## 2. Ai thấy gì

| Người | Thấy và làm được | Không thấy |
|---|---|---|
| Hy (nhóm Quản trị) | Tất cả | |
| Quản lý | Những màn hình Hy tick trong Cài đặt. Quản lý vườn chấm công cho nhân sự | Lương và Tài chính, trừ khi Hy cho |
| Tổ trưởng | Chấm công: danh sách ngày | **Mọi số tiền** |
| Cổ đông (nhóm "Cổ đông góp vốn" có sẵn) | Tài chính, chỉ xem, xem hết mọi khoản | Các menu còn lại |

Quyền chặn ở BE. API không trả tiền cho người không có quyền, không chỉ ẩn trên màn hình.

## 3. Menu

| Menu | Bên trong |
|---|---|
| Tổng quan | Bản đồ vườn, việc hôm nay, thời tiết. Bấm khối thời tiết thì mở trang Thời tiết. Góc trên có 3 nút mở pop-up: Thông báo, Lịch sử, Cài đặt |
| Đồi canh tác | Các đồi (có sổ cây), Nhật ký canh tác, Cẩm nang |
| Kho | Vật tư, nhập, xuất, sổ kho |
| Chấm công | Danh sách ngày, Tiền khoán (thợ khoán); Nhân sự, Lương (người làm thường xuyên) |
| Chi phí | Chi phí, Nhân công, Tài chính |
| Sự cố | Hư hỏng, chuyện cần sửa: chưa xử lý, đã xử lý |
| AI Sâu bệnh | Chụp ảnh, lịch sử. Nằm cuối menu |

- Thời tiết không có trong menu.
- **Nói AI** là nút riêng màu xanh, không phải một mục menu.
- Điện thoại: dưới đáy chỉ có 4 nút Tổng quan, Đồi, Chấm công, Thêm. Các mục còn lại nằm trong trang Thêm. Hy đã cho **bỏ nút dấu cộng**, đừng thêm lại.

## 4. Dữ liệu chảy qua các phần

```mermaid
flowchart LR
  CC[Chấm công: thêm người, loại việc, đồi] --> TK[Tiền khoán: điền tiền, xong việc, trả tiền]
  CC -- hôm nay ai đang làm gì --> DOI[Đồi canh tác: thẻ từng đồi]
  NS -- hôm nay ở đồi nào, làm gì --> DOI
  CC -- người cuối xong việc, tự ghi --> NK
  NS[Nhân sự: chấm cả ngày, nửa ngày, nghỉ] -- ngày công --> LG[Lương: đặt mức, trả lương]
  LG -- lương đã trả, theo ngày trả --> CP
  LG -. trả rồi thì khóa tháng .-> NS
  NK[Nhật ký canh tác] -- tự trừ kho --> KHO[Kho]
  TK -- tiền đã trả, theo ngày trả --> CP[Chi phí]
  KHO -- tiền mua, theo ngày nhập --> CP
  KHAC[Chi phí khác tự ghi] --> CP
  TK -- từng thợ theo tháng --> NC[Nhân công]
  TC[Tài chính: vốn, vay, lãi] -. không cộng vào .-> CP
  CN[Cẩm nang: việc theo giai đoạn cây] -- bấm Giao việc --> CC
  AI[Nói AI: nói, gõ, chụp bill] -- bản nháp giao việc --> CC
  AI -- bản nháp sự cố --> SC[Sự cố]
  AI -- phân, thuốc trên bill --> KHO
  AI -- đồ khác trên bill --> KHAC
```

Chi phí **không chép** tiền công, lương và tiền vật tư sang bảng của mình. Mỗi lần xem thì cộng lại từ Tiền khoán, Lương và Kho, nên sửa ở gốc là tổng đổi theo.

## 5. Các luật Hy đã chốt

### Tiền khoán (27/12/2026)

- Mỗi việc là của một thợ, có tiền riêng. Tổ trưởng ghi người và việc trước, giám đốc điền tiền sau.
- 29/12/2026: người có quyền Sửa ở Tiền khoán thì nhập tiền luôn khi thêm người, **mỗi người một ô riêng**, kiểu trọn gói. Chưa chốt giá thì để trống. Tổ trưởng không thấy ô này, máy chủ cũng chặn. Giao lại thì không chép tiền.
- Thành tiền: trọn gói là số nhập vào; theo số lượng hoặc diện tích là khối lượng x đơn giá.
- Trạng thái: chưa xong ⇄ đã xong → đã trả. Trả rồi thì khóa.
- Thực trả = thành tiền - số trừ. Số trừ và lý do do người trả tự nhập, app không tự trừ.

### Nhân sự và Lương (28/12/2026)

Cho người làm thường xuyên: 1 quản lý vườn, 1 kỹ thuật (làm không đủ ngày). Không lẫn với thợ khoán.

- Mỗi ngày chấm một lần: **Cả ngày** (1), **Nửa ngày** (0,5) hoặc **Nghỉ** (0). Không bấm giờ. Không chấm trước cho ngày chưa tới.
- Quản lý vườn chấm cho cả hai người, Hy sửa được. **Tiền lương chỉ Hy thấy.**
- Mỗi người một cách trả, Hy chọn:

| Cách trả | Lương tháng đó |
|---|---|
| Lương tháng | Đúng số Hy đặt. **Nghỉ không trừ** |
| Lương ngày | Số ngày công x tiền một ngày |

- Trả mỗi tháng một lần. Trả rồi thì khóa chấm công tháng đó và giữ nguyên số tiền, kể cả khi đổi mức lương. Bấm nhầm thì hủy lần trả.

### Kho (28/12/2026)

- Tiền hàng còn trong kho tính theo nhập trước xuất trước. Ghi giá của 1 đơn vị.
- Báo sắp hết khi số còn lại xuống dưới mức Hy tự đặt. Không theo dõi hạn dùng.
- Phiếu ghi sai thì hủy, không sửa.

### Nhật ký canh tác (28/12/2026)

- Ghi nhật ký có dùng vật tư thì tự trừ kho. Hủy nhật ký thì hàng trở lại kho.
- Ngày hết cách ly = ngày phun + số ngày cách ly của thuốc.

### Nhóm thuốc, chống lờn (28/12/2026)

- Mỗi thuốc trong Kho có hoạt chất, trị gì (sâu, rầy, nhện đỏ, nấm, bọ trĩ, rệp, khác) và nhóm **IRAC** (thuốc sâu, rầy, nhện) hoặc **FRAC** (thuốc nấm).
- Hoạt chất tra ra nhóm bằng bảng `moa_ingredients` trong database, **AI không tự nghĩ ra nhóm**. AI chỉ đọc nhãn, Hy xem lại rồi mới Lưu. Chất chưa có trong bảng thì tự nhập nhóm.
- Nhật ký không lưu nhóm riêng mà đọc từ thuốc đã dùng, nên sửa nhóm ở Kho thì nhật ký cũ hiện theo.
- **Nhắc trùng nhóm:** so với **lần phun liền trước ở đồi đó**. Trùng thì nhắc, **vẫn cho lưu**. Nhóm `UN` (chưa rõ) thì không nhắc.

### Việc kèm vật tư, ảnh, Giao lại (28/12/2026)

- Giao việc ghi được **lượng dự kiến** và một ảnh. Lượng dự kiến **chưa trừ kho**.
- Người cuối bấm Xong việc thì app hỏi lại lượng, điền sẵn số dự kiến. Bấm lưu mới trừ kho theo số thật.
- **Giao lại** trên việc cũ: chép loại việc, tên, đồi, người và vật tư sang việc mới, chỉ cần chọn ngày. Không chép tiền.

### Cẩm nang (28/12/2026)

- Mỗi đồi chọn một giai đoạn (cây con, ra hoa, nuôi trái...). Mỗi giai đoạn có danh sách việc nên làm, Hy sửa được.
- **Tuổi cây (Hy yêu cầu 29/12/2026)** = tháng này trừ tháng trồng. Đủ 12 tháng là sang năm mới: trồng 06/2024, tới 12/2026 là 2 năm 6 tháng, đang năm thứ 3. Chỉ có năm mà chưa có tháng thì không tính.
- Biết tháng trồng thì app tự chọn giai đoạn cây con theo đúng tên giai đoạn: năm 1, năm 2 và 3, năm 4. Người dùng đã chọn giai đoạn cho trái thì theo người dùng. Qua năm thứ 4 thì app không đoán, nhắc chọn giai đoạn cho trái. (Cách ghép này **chờ Hy xác nhận**.)
- Giai đoạn do app chọn thì bắt đầu từ ngày 1 của tháng cây vào tuổi đó.
- Tổng quan gợi ý mỗi đồi **một** việc: việc đầu tiên trong giai đoạn chưa làm và chưa giao. Bấm là sang Giao việc, đã điền sẵn.
- Nội dung có sẵn là bản nháp, **chờ Hy duyệt**. Không ghi liều thuốc.

### Sổ cây (28/12/2026)

- Mỗi đồi có **số cây đang sống**. Cây chết thì trừ, trồng dặm thì cộng, mỗi lần ghi một dòng có ngày và ghi chú.
- Đồi chưa có số cây thì phải nhập số cây trước. Số cây chết không được nhiều hơn số đang sống.
- Xóa dòng ghi sai thì số cây trở lại như trước.
- **Biết cây nào chết, cây nào cần dặm** (Hy chốt 29/12/2026): ghi cây chết thì ghi vị trí (ví dụ hàng 3 cây 12) và chụp ảnh. Không bắt buộc, nhưng bỏ trống thì không biết là cây nào.
- Số cần dặm = số cây chết trừ số đã dặm **vào đúng chỗ đó**. Hiện ở Sổ cây và trên thẻ đồi.
- Dặm xong thì bấm "Đã dặm" ở chỗ đó. Dặm một phần cũng được, chỗ đó vẫn còn trong danh sách tới khi đủ. "Trồng thêm chỗ khác" cộng số cây nhưng không trừ số cần dặm.
- Không dặm quá số còn thiếu, không ghi ngày dặm trước ngày cây chết. Chỗ đã dặm thì phải xóa dòng trồng dặm trước mới xóa được dòng cây chết.

### Sự cố (28/12/2026)

- Ghi chuyện gì, ở đồi nào (hoặc cả vườn), kèm ảnh nếu có. Xử lý xong thì ghi đã sửa thế nào, bấm nhầm thì mở lại.
- **Có sự cố mới thì điện thoại tự hiện tin**, kể cả khi đóng app (Hy chọn 28/12/2026). Bấm vào tin thì mở menu Sự cố.
- Mỗi máy tự bật ở Cài đặt. Chỉ người xem được sổ Sự cố mới bật được. Người vừa báo không nhận tin của chính mình.
- Đăng xuất hoặc bị thu quyền thì máy đó thôi nhận tin. Đúng người đó đăng nhập lại thì tự bật tiếp.
- Không gửi được tin thì sự cố vẫn lưu bình thường.

```mermaid
flowchart LR
  A[Bấm Lưu sự cố] --> B[Lưu vào sổ]
  B --> C{Ai xem được sổ, đã bật, không phải người báo}
  C --> D[Mã hóa, gửi qua Google, Apple hoặc Mozilla]
  D --> E[Điện thoại hiện tin]
  E -- bấm --> F[Menu Sự cố]
```

### Nói AI (28/12/2026)

```mermaid
flowchart LR
  A[Nói, gõ hoặc chụp hóa đơn] --> B[Gemini đọc]
  B --> C{Là gì}
  C -- giao việc --> D[Form Giao việc điền sẵn]
  C -- sự cố --> E[Form Báo sự cố điền sẵn]
  C -- hóa đơn --> F[Bảng từng dòng để xem lại]
  D --> S[Hy bấm Lưu mới ghi]
  E --> S
  F --> S
```

- **AI chỉ điền sẵn, không tự ghi gì vào database.** Hy bấm Lưu mới ghi.
- Hóa đơn: phân, thuốc thành phiếu nhập Kho có giá; đồ khác vào Chi phí khác. Cả hóa đơn lưu trong một lần, một dòng lỗi thì không ghi dòng nào.
- AI chỉ chọn được đồi và vật tư có thật trong app, không chắc thì để trống cho Hy điền.
- Dùng Gemini, mỗi loại việc (nghe nói, đọc hóa đơn, đọc nhãn) chọn một model ở Cài đặt, Model AI. Khóa để trong `backend/.env` (`GEMINI_API_KEY`).

### Pop-up ở Tổng quan (28/12/2026)

| Mục | Hiện gì |
|---|---|
| Thông báo | Theo thứ tự: việc trễ hạn, sự cố chưa xử lý, việc hết hạn hôm nay, đồi đang cách ly thuốc, vật tư sắp hết. Bấm một dòng thì mở đúng menu |
| Lịch sử, Việc gần nhất | Mỗi loại việc một dòng: lần gần nhất, ở đồi nào, mấy lần trong 30 ngày (tính cả hôm nay) |
| Lịch sử, Dòng thời gian | 50 việc mới nhất, gom theo ngày |
| Cài đặt | Người đang đăng nhập, bật báo sự cố về máy này, đổi mật khẩu, đăng xuất, tất cả cài đặt |

- Lịch sử lấy từ Nhật ký canh tác, bỏ dòng đã hủy. Ai không được xem nhật ký thì không có mục Lịch sử.
- Chỉ sự cố mới được gửi tin về điện thoại. Các mục khác chỉ hiện khi mở app.

### Không chia lô (Hy chốt 28/12/2026)

- Màn hình chỉ có đồi, không có lô. Giao việc, nhật ký, kho, chấm công nhân sự, AI Sâu bệnh đều chọn đồi.
- Trong database, mỗi đồi vẫn có đúng một lô ngầm (`plots`), vì việc và nhật ký gắn theo `plot_id`. Thêm đồi thì app tự tạo lô ngầm.
- Bỏ tick "Đang canh tác" thì đồi đó không chọn được khi ghi việc mới, dữ liệu cũ vẫn còn.

### Chấm công nối với Đồi canh tác (28/12/2026)

```mermaid
flowchart TD
  A[Giao việc: ai, loại việc, đồi, ngày] --> B[Vào làm, Về: thẻ đồi hiện tình trạng]
  B --> C{Bấm Xong việc}
  C -- còn người khác chưa xong --> D[Chỉ đánh dấu người này xong]
  C -- người cuối, việc không dùng phân thuốc --> F[Ghi 1 dòng nhật ký, có tên mọi người]
  C -- người cuối, bón phân, phun thuốc, xử lý ra hoa --> E[Hỏi đã dùng bao nhiêu]
  E -- lưu --> F
  E -- lưu --> G[Trừ kho]
  F --> H{Mở lại việc của một người}
  H --> I[Hủy dòng nhật ký, trả hàng về kho]
```

- Giao việc phải chọn loại việc, cùng 7 loại với nhật ký.
- Nhiều người chung một việc thì **một dòng nhật ký, ghi khi người cuối xong**. Chung một việc nghĩa là cùng loại, cùng tên việc, cùng đồi, cùng ngày bắt đầu.
- Việc có phân thuốc thì người bấm Xong việc cuối cùng nhập lượng đã dùng. App không tự đoán lượng.
- Ngày trong nhật ký là ngày người cuối xong. Bấm Về cuối ngày thì chưa ghi.
- Quản lý vườn, kỹ thuật: chấm Cả ngày hoặc Nửa ngày xong thì chọn thêm đồi và việc, một ngày ghi được nhiều đồi. Phần này chỉ để xem ai ở đâu: **không** đổi ngày công, lương và **không** tự ghi nhật ký.

### Tất cả các đồi (29/12/2026)

- Giao việc và chấm công nhân sự chọn được **Tất cả các đồi**. Trong database là `plot_id` trống.
- Nghĩa là **mọi đồi đang canh tác**, không gồm đồi đất rừng.
- Là **một việc**: mỗi người một khoản tiền, bấm Xong một lần, nhập phân thuốc một lần cho cả vườn, nhật ký **một dòng** ghi "Tất cả các đồi". App không chia tiền hay phân thuốc cho từng đồi.
- Lọc nhật ký theo đồi nào cũng thấy dòng này. Thẻ từng đồi, Tổng quan, Cẩm nang, ngày cách ly và lần phun trước đều tính việc này cho từng đồi.
- Phun tất cả các đồi thì so nhóm thuốc với lần phun trước của **mọi** đồi, trùng đồi nào cũng nhắc.
- Form tự ghi nhật ký và Nói AI chưa có lựa chọn này.

### Chi phí (28/12/2026)

- Xem theo ngày, tháng, năm.
- **Tổng = tiền khoán đã trả + lương đã trả + vật tư mua về kho + chi phí khác.**

| Phần | Tính số nào | Tính vào ngày nào |
|---|---|---|
| Tiền khoán | Thực trả | Ngày bấm trả tiền |
| Lương | Lương đã trả, là một dòng riêng | Ngày trả lương |
| Vật tư | Số lượng x giá mua của từng phiếu nhập, trừ phiếu đã hủy | Ngày nhập kho |
| Chi phí khác | Số tiền tự ghi, kèm "Mua cái gì" | Ngày chi |

- Người không được xem Lương thì trang Chi phí không có dòng Lương, và tổng cũng không gồm lương (Claude chọn cách này để giữ đúng ý "lương chỉ Hy thấy", đã báo Hy).
- **Tăng, giảm %** = (kỳ này - kỳ trước) / kỳ trước. Kỳ trước là ngày, tháng hoặc năm liền trước. Kỳ trước bằng 0 thì không hiện.
- Tiền lãi vay **không** cộng vào chi phí.
- Phiếu nhập chưa ghi giá thì không cộng được, app báo có bao nhiêu phiếu như vậy.

### Nhân công theo tháng (28/12/2026)

Chỉ có thợ khoán, không có nhân sự ăn lương. Mỗi thợ một dòng:

| Cột | Nghĩa |
|---|---|
| Việc xong, Tiền khoán | Việc có ngày **làm xong** trong tháng, và thành tiền của những việc đó |
| Đã trả trong tháng | Thực trả có ngày trả trong tháng, kể cả trả cho việc tháng trước |
| Còn nợ | **Cộng dồn** tới hết tháng: việc đã xong mà chưa trả, gồm cả tháng trước |

Đầu trang có tổng cả vườn: Tiền khoán, Đã trả, Còn nợ. Lọc được **Còn nợ** (còn ít nhất một việc xong chưa trả, kể cả chưa ghi tiền) và **Đã trả hết**.

Việc chưa xong thì chưa tính là nợ. Vì trả có thể cho việc tháng trước nên "Tiền khoán - Đã trả" không nhất thiết bằng "Còn nợ".

### Tài chính (28/12/2026)

- Chỉ là danh sách thu chi vốn, không làm bảng cân đối hai cột như file Excel.
- 10 loại: Góp vốn, Vay tiền, Trả nợ gốc, Trả lãi vay, Chi đầu tư, Gửi tiết kiệm, Rút tiết kiệm, Lãi tiền gửi, Tạm ứng, Hoàn tạm ứng.
- Mỗi khoản có ngày, loại, số tiền, tên người hoặc ngân hàng, ghi chú.
- Lãi vay tự nhập mỗi lần trả, app không tính theo lãi suất.
- Nợ gốc còn lại = Vay tiền - Trả nợ gốc. Còn gửi = Gửi - Rút. Còn tạm ứng = Tạm ứng - Hoàn. Cộng từ trước tới nay, không theo tháng.

### AI Sâu bệnh (28/12/2026)

- Làm giao diện trước: chụp ảnh, chọn đồi, ghi dấu hiệu, xem lại. **Chưa nối AI**, Hy chưa chọn dịch vụ.
- Khi có AI thì trả lời tên bệnh nghi ngờ và cách kiểm tra lại. Không gợi ý thuốc.
- Ảnh được thu nhỏ trên máy trước khi gửi, vị trí GPS trong ảnh bị bỏ.

### Luật chung khi viết code

- Tiền làm tròn tới 1 đồng, từ 0,5 đồng thì lên. Chỉ BE tính tiền, FE chỉ hiện.
- Ngày tính theo giờ Việt Nam.
- Mỗi lần ghi có `request_id`: mất sóng rồi bấm Lưu lại thì không ghi hai lần.
- Mọi lần thêm, sửa, xóa ghi vào `audit_logs` trong cùng transaction.
- Module này cần số của module kia thì gọi `service` của module kia, không đọc thẳng bảng.

## 6. Tìm ở đâu

| Phần | Tài liệu | BE (`backend/src/modules/`) | FE (`frontend/src/app/app-core/`) |
|---|---|---|---|
| Đồi | [doi-va-lo.md](doi-va-lo.md) | `farm/plots` | `farm/plots` |
| Nhật ký canh tác | [nhat-ky-canh-tac.md](nhat-ky-canh-tac.md) | `farm/farm_logs` | `farm/farm-logs` |
| Kho | [kho-vat-tu.md](kho-vat-tu.md) | `warehouse/stock` | `warehouse/stock` |
| Danh sách ngày | [danh-sach-ngay.md](danh-sach-ngay.md) | `labor/attendance` | `labor/attendance` |
| Tiền khoán | [viec-khoan.md](viec-khoan.md) | `labor/work_orders` | `labor/work-orders` |
| Nhân sự, Lương | [nhan-su-luong.md](nhan-su-luong.md) | `labor/staff`, `labor/salaries` | `labor/staff`, `labor/salaries` |
| Chi phí, Nhân công, Tài chính | [chi-phi-tai-chinh.md](chi-phi-tai-chinh.md) | `finance/*` | `finance/*` |
| AI Sâu bệnh | [sau-benh.md](sau-benh.md) | `pests/diagnoses` | `pests/diagnoses` |
| Cẩm nang | [cam-nang.md](cam-nang.md) | `farm/guides` | `farm/guides` |
| Sự cố | [su-co.md](su-co.md) | `incidents/reports` | `incidents/reports` |
| Tin về điện thoại | [su-co.md](su-co.md) | `src/push/` (ngoài `modules/`) | `services/push.service.ts`, `shared/push-toggle` |
| Nói AI, Model AI | [noi-ai.md](noi-ai.md) | `ai/assistant`, `settings/ai_models` | `ai/assistant`, `settings/ai-models` |
| Tổng quan, thời tiết | [tong-quan-thoi-tiet.md](tong-quan-thoi-tiet.md) | `overview`, `weather` | `overview`, `weather` |
| Quyền | [dang-nhap-phan-quyen.md](dang-nhap-phan-quyen.md) | `settings`, `auth/screen.rs` | `settings` |

### Muốn sửa thì sửa ở đâu

| Muốn đổi | Sửa hàm hoặc file này | Test phải chạy |
|---|---|---|
| Khi nào gửi tin sự cố, nội dung tin | `create` trong `incidents/reports/service.rs` | `backend/tests/push.rs` |
| Ai nhận tin về điện thoại | `list_viewers` trong `backend/src/push/repo.rs` | `backend/tests/push.rs` |
| Nút bật, tắt tin trên máy | `services/push.service.ts`, `shared/push-toggle` | `push.service.spec.ts` |
| Số cây cần dặm, chỗ nào chưa dặm | View `tree_missing` (đổi thì tạo migration mới), `add_tree_change` trong `farm/plots/service.rs` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Cách tính lương, trừ ngày nghỉ | `salary_amount` trong `labor/salaries/service.rs` | `backend/tests/labor_staff.rs` |
| Nửa ngày tính bao nhiêu công | Câu SQL `list` trong `labor/staff/repo.rs` | `backend/tests/labor_staff.rs` |
| Thêm loại ngày công (ví dụ nghỉ phép) | `DayStatus` trong `labor/staff/model.rs`, `CHECK` của `staff_days` (migration mới), `staff.type.ts`, `VI.staff.status` | `labor_staff.rs`, `labor-staff.spec.ts` |
| Khi nào tự ghi nhật ký, ai chung một việc | `log_finished` trong `labor/work_orders/service.rs`, `lock_group` trong `repo.rs` | `backend/tests/labor_farm_logs.rs` |
| Việc nào phải hỏi phân thuốc | `needs_supplies` trong `farm/farm_logs/model.rs` | `backend/tests/labor_farm_logs.rs` |
| Ô hỏi phân thuốc khi xong việc | `shared/finish-box`, `shared/supplies-used` (form nhật ký cũng dùng) | `labor-attendance.spec.ts`, `farm-logs.spec.ts` |
| Đồi, lô ngầm, số cây, năm trồng, đang canh tác | `farm/plots/service.rs`, màn hình `farm/plots/process` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Việc cho tất cả các đồi | FE: `shared/hill-pipe.ts`, `isAtHill` trong `overview/dashboard/dashboard.view.ts`. BE: các câu SQL có `plot_id IS NULL` trong `farm/farm_logs/repo.rs`, `farm/guides/repo.rs` | `medicine_groups.rs`, `labor_staff.rs`, `labor-attendance.spec.ts` |
| Ô tiền khoán khi thêm người | `set_first_amount` trong `labor/work_orders/service.rs`, `attendance/module/worker-picker` | `labor_attendance.rs`, `labor-attendance.spec.ts` |
| Thẻ đồi hiện hôm nay ai làm gì | `hillToday` trong `farm/plots/plots.view.ts` | `plots.view.spec.ts`, `farm-plots.spec.ts` |
| Nhân sự ở đồi nào, làm gì | `add_work` trong `labor/staff/service.rs`, `staff/module/day-works` | `labor_staff.rs`, `labor-staff.spec.ts` |
| Thêm loại việc trên đồi | `FarmLogKind` (BE), `shared/farm-work.ts`, `VI.farmLogs.kinds`, `CHECK` của `farm_logs`, `work_orders`, `staff_day_works` (migration mới) | `farm_logs.rs`, `labor_farm_logs.rs` |
| Tổng chi phí gồm những gì | `summary` trong `finance/expenses/service.rs` | `backend/tests/finance.rs` |
| Cách tính "Còn nợ" của thợ | `list_worker_reports` trong `labor/work_orders/repo.rs` | `backend/tests/finance.rs` |
| Thành tiền, thực trả tiền khoán | `labor/work_orders/service.rs` | `backend/tests/labor_work_orders.rs` |
| Khi nào nhắc trùng nhóm thuốc | `repeatedGroups` trong `shared/farm-work.ts`, `list_last_sprays` trong `farm/farm_logs/repo.rs` | `farm-work.spec.ts`, `backend/tests/medicine_groups.rs` |
| Thêm hoạt chất vào bảng IRAC, FRAC | Migration mới thêm dòng vào `moa_ingredients` | `backend/tests/medicine_groups.rs` |
| Giao lại chép những gì | `labor/attendance/process/process.ts`, `list_coworkers` trong `labor/work_orders/repo.rs` | `labor-attendance.spec.ts` |
| Gợi ý việc theo Cẩm nang | `suggestions` trong `farm/guides/service.rs` | `backend/tests/farm_guides.rs` |
| Cộng trừ số cây | `farm/plots/service.rs`, màn hình `farm/plots/trees` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Pop-up báo những gì, thứ tự | `listNotices` trong `overview/dashboard/dashboard.view.ts` | `overview-dashboard.spec.ts` |
| "Việc gần nhất", số lần trong 30 ngày | `list_recent` trong `farm/farm_logs/repo.rs` | `backend/tests/overview_dashboard.rs` |
| Câu dặn AI, AI trả về những gì | `ai/assistant/prompt.rs`, đọc câu trả lời ở `read.rs` | `backend/tests/ai_assistant.rs` |
| Hóa đơn: dòng nào vào Kho, dòng nào vào Chi phí | `save_bill` trong `ai/assistant/service.rs` | `backend/tests/ai_assistant.rs`, `ai-assistant.spec.ts` |
| Model AI mặc định, thêm loại việc cho AI | `settings/ai_models/service.rs`, `AI_TASKS` trong `model.rs` | `backend/tests/ai_assistant.rs` |
| Tăng giảm % của Chi phí | `Period::previous` trong `shared/period.rs`, `finance/expenses/service.rs` | `backend/tests/finance.rs` |
| Màu, cỡ chữ, ô biểu tượng | Các biến và khối đầu `frontend/src/styles.scss` | `app-core.spec.ts` |
| Tiền hàng trong kho | `warehouse/stock/` | `backend/tests/warehouse_stock.rs` |
| Ai thấy màn hình nào | `auth/screen.rs` và `shared/screen-code.ts`, sửa cả hai | `backend/tests/settings_permission_groups.rs` |
| Chữ trên màn hình | `frontend/src/app/shared/i18n/vi.ts` | Playwright của màn hình đó |

Đổi luật thì làm theo thứ tự: hỏi Hy, sửa file này, sửa test cho đúng luật mới, sửa code, chạy test.

## 7. Chưa chốt, đừng tự làm

- AI đọc nhật ký rồi khuyên: Hy muốn có **sau này**, chỉ nói nhóm thuốc và thời điểm, không nêu tên thuốc, không nêu liều.
- Hy đã chọn **không làm**: âm lịch và tiết khí ở Tổng quan, kiểm kê kho, 4 đài thời tiết.
- Dịch vụ AI nhận diện sâu bệnh, và nơi lưu ảnh khi đưa lên mạng (hiện lưu trong database).
- Chia chi phí chung theo đồi, chi phí trên mỗi ha, hạn mức mỗi tháng.
- Ngưỡng gió, mưa để gợi ý phun hoặc tưới.
- Tạm ứng lương, thưởng, trừ tiền, nghỉ phép có lương của nhân sự.
- Có tách quyền bấm trả tiền khỏi quyền điền tiền hay không.
