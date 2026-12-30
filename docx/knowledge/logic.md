# Ngữ cảnh và luồng logic của app

**Liên quan:** toàn bộ `backend/src/modules/`, `frontend/src/app/app-core/`
**Cập nhật:** 2026-12-30

> Đọc file này trước khi viết code nghiệp vụ. Đây là bản tóm tắt những gì Hy đã chốt và các phần nối với nhau ra sao. Chi tiết từng phần nằm ở file riêng ghi trong mục 6. **Cách tính tiền nằm ở [finance.md](finance.md).**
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
| Tổ trưởng | Chấm công: chỉ phần thợ khoán, chỉ thêm được thợ khoán | **Mọi số tiền** |
| Cổ đông (nhóm "Cổ đông góp vốn" có sẵn) | Tài chính, chỉ xem, xem hết mọi khoản | Các menu còn lại |

Quyền chặn ở BE. API không trả tiền cho người không có quyền, không chỉ ẩn trên màn hình.

## 3. Menu

| Menu | Bên trong |
|---|---|
| Tổng quan | Bản đồ vườn, việc hôm nay, thời tiết. Góc trên có 3 nút mở pop-up: Thông báo, Lịch sử, Cài đặt. Điện thoại có thêm hàng biểu tượng mở các menu khác |
| Đồi canh tác | Ba thẻ: Các đồi (có sổ cây), Sự cố (kèm số chưa xử lý), Nhật ký canh tác. Hy chốt 30/12/2026 |
| Kho | Vật tư, nhập, xuất, sổ kho |
| Chấm công | **Một trang**, không trả tiền: người làm tháng ở trên, thợ khoán ở dưới. Hy chốt 30/12/2026 |
| Chi phí | Ba thẻ: Chi phí, Tiền công (tiền khoán và lương), Vật tư. Hy chốt 30/12/2026 |
| Tài chính | Ba thẻ: Tổng quan (số chính), Sổ ghi (mọi tiền vào, tiền ra theo ngày), Nợ (khoản vay, còn phải trả, tiền trả hộ). Hy chốt 29/12/2026 |
| AI Cẩm nang | Ba thẻ: Cẩm nang (mở trước, có ô hỏi AI), Sâu bệnh (chụp ảnh, cách xử lý, kết quả), Thư viện (bệnh, phòng bệnh, chăm sóc theo năm). Nằm cuối menu |

- Thời tiết và Cài đặt không có trong menu. Thời tiết mở từ khối thời tiết, Cài đặt mở từ nút góc trên ở Tổng quan.
- Tiền công, Lương, Nhân công chỉ đổi chỗ trong menu, đường dẫn và mã quyền vẫn là `labor/work-orders`, `labor/salaries`, `finance/labor-costs`. Trang Lương từng tháng và Nhân công theo thợ mở bằng chữ ở cuối thẻ Tiền công; ai chỉ có quyền một trong các trang đó thì trang đó tự hiện thành thẻ (`mergedInto` trong `router.ts`).
- Cẩm nang chỉ đổi chỗ trong menu, đường dẫn và mã quyền vẫn là `farm/guides`. Mục menu đang mở tìm theo module (`findArea` trong `app-core/router.ts`), không theo phần đầu của đường dẫn.
- **Nói AI** là nút riêng màu xanh, không phải một mục menu.
- Điện thoại: dưới đáy có 3 nút **Tổng quan, Nói AI (tròn, ở giữa), Chấm công** (Hy chốt 30/12/2026). Hy đã cho **bỏ nút dấu cộng**, đừng thêm lại.

## 4. Dữ liệu chảy qua các phần

```mermaid
flowchart LR
  CC[Chấm công, thợ khoán: người, việc, đồi, hạn, giá] --> TK[Tiền công: ghi giá, đưa trước, trả tiền]
  CC -- hôm nay ai đang làm gì --> DOI[Đồi canh tác: thẻ từng đồi]
  NS -- hôm nay ở đồi nào, làm gì --> DOI
  CC -- người cuối xong việc, tự ghi --> NK
  NS[Chấm công, người làm tháng: cả ngày, nửa ngày, nghỉ, ngày vào, ngày nghỉ hẳn] -- ngày công --> LG[Tiền công, phần lương: đặt mức, trả lương]
  LG -- lương đã trả, theo ngày trả --> CP
  LG -. trả rồi thì khóa tháng .-> NS
  NK[Nhật ký canh tác] -- tự trừ kho --> KHO[Kho]
  TK -- tiền đã trả, theo ngày trả --> CP[Chi phí]
  KHO -- tiền mua, theo ngày nhập --> CP
  KHAC[Chi phí khác tự ghi] --> CP
  TK -- từng thợ theo tháng --> NC[Nhân công]
  TC[Tài chính: vốn, vay, lãi] -. không cộng vào .-> CP
  CP -- tổng mọi khoản, trừ vào quỹ --> TC
  KHO -- đã mua, đã dùng theo đồi --> VT[Vật tư]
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
- 29/12/2026: người có quyền Sửa ở Tiền công thì nhập tiền luôn khi thêm người, **mỗi người một ô riêng**, kiểu trọn gói. Chưa chốt giá thì để trống. Tổ trưởng không thấy ô này, máy chủ cũng chặn. Giao lại thì không chép tiền.
- Thành tiền: trọn gói là số nhập vào; theo số lượng hoặc diện tích là khối lượng x đơn giá.
- Trạng thái: chưa xong ⇄ đã xong → đã trả. Trả hết rồi thì khóa. Trả nhiều đợt được, xem phần Chi phí và Tài chính.
- Thực trả = thành tiền - số trừ. Số trừ và lý do do người trả tự nhập, app không tự trừ, kể cả khi trễ hạn.
- 30/12/2026: thẻ **Tiền công** gộp tiền khoán và lương. "Cần trả" là của mọi tháng, không chọn tháng. Ai không có quyền Lương thì tổng này không gồm lương. Công thức ở mục 2 của [finance.md](finance.md).

### Thợ khoán theo hạn việc (30/12/2026)

Hy: khoán là đã tính công cho cả việc, "tôi ko quan tâm là đã về hay chưa".

- Mỗi việc có từ ngày, đến ngày, tiền khoán. Số ngày tính cả ngày đầu và ngày cuối.
- Chỉ có hai lần bấm: **Vào làm**, rồi **Xong việc**. Bấm nhầm thì có "Bấm nhầm, chưa vào làm" và "Mở lại". Không còn nút Về, giờ vào, giờ về.

| Tình trạng | Khi nào |
|---|---|
| Chưa vào làm | Chưa bấm Vào làm. Qua ngày hẹn vào làm thì ghi trễ mấy ngày |
| Đang làm | Đã vào làm, còn hạn. Hiện "Hôm nay là ngày 2/3" |
| Quá hạn N ngày | Qua đến ngày mà chưa bấm Xong việc, kể cả chưa vào làm. Đứng đầu danh sách |
| Đã xong | Xong hôm nay thì còn hiện, qua hôm sau nằm ở Tiền công |

- **Một nút Thêm người** cho cả hai loại người. Tổ trưởng chỉ thêm được thợ khoán và không thấy tiền.
- Giờ vào, giờ về đã chấm trước 30/12/2026 vẫn còn trong database, app không hiện nữa.

### Người làm tháng và Lương (28/12/2026)

Cho người làm thường xuyên: 1 quản lý vườn, 1 kỹ thuật (làm không đủ ngày). Không lẫn với thợ khoán.

- Mỗi ngày chấm một lần: **Cả ngày** (1), **Nửa ngày** (0,5) hoặc **Nghỉ** (0). Không bấm giờ. Không chấm trước cho ngày chưa tới.
- Quản lý vườn chấm cho cả hai người, Hy sửa được. **Tiền lương chỉ Hy thấy.**
- Mỗi người một cách trả, Hy chọn:

| Cách trả | Lương tháng đó |
|---|---|
| Lương tháng | Đúng số Hy đặt. **Nghỉ không trừ** |
| Lương ngày | Số ngày công x tiền một ngày |
| Lương tháng, vào hoặc nghỉ hẳn giữa tháng (Hy chốt 30/12/2026) | Lương tháng ÷ số ngày trong tháng x số ngày từ lúc vào tới lúc nghỉ, tính cả hai đầu |

- **Nghỉ hẳn** thì không xóa: ngày công, lương cũ còn nguyên, lương chưa trả vẫn nằm ở Tiền công, bấm tên để làm lại. Không chấm được ngày trước khi vào làm hoặc sau khi nghỉ hẳn.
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
- Biết tháng trồng thì app tự chọn giai đoạn cây con theo đúng tên giai đoạn: năm 1, năm 2 và 3, năm 4. Người dùng đã chọn giai đoạn cho trái thì theo người dùng. Qua năm thứ 4 thì app không đoán, nhắc chọn giai đoạn cho trái. (**Hy đã chốt 29/12/2026.**)
- Giai đoạn do app chọn thì bắt đầu từ ngày 1 của tháng cây vào tuổi đó.
- Tổng quan gợi ý mỗi đồi **một** việc: việc đầu tiên trong giai đoạn chưa làm và chưa giao. Bấm là sang Giao việc, đã điền sẵn.
- Nội dung có sẵn là bản nháp, **chờ Hy duyệt**. Không ghi liều thuốc.
- **Hỏi AI trong Cẩm nang (Hy chốt 30/12/2026)**:
  - Menu tên **AI Cẩm nang**, ba thẻ: Cẩm nang (mở trước), Sâu bệnh, Thư viện. Không có thẻ AI Tư vấn riêng, Hy cho gộp vào Cẩm nang.
  - Đầu trang Cẩm nang có một ô hỏi. **Hỏi một câu, AI trả lời cho mọi đồi đang canh tác** (số đồi lấy theo dữ liệu, gọi AI một lần cho cả vườn). Bên dưới vẫn là Cẩm nang từng đồi, dùng được khi chưa có khóa Gemini.
  - Mỗi đồi một việc nên làm nhất: vì sao, khi nào, nguồn "Theo Cẩm nang" hoặc "AI gợi ý, chưa kiểm chứng". **Nguồn do máy chủ quyết định:** việc phải có thật trong giai đoạn của đồi đó mới ghi "Theo Cẩm nang".
  - Không có việc thì nói không cần làm, không hiện nút. Việc đang có người làm thì ghi đã giao. Đồi chưa chọn giai đoạn thì nhắc chọn trước.
  - Không nói tên thuốc, không nói liều. AI lỡ nói thì máy chủ bỏ câu trả lời của đồi đó.
  - AI **không tự giao việc**. Giao việc chỉ mở phiếu điền sẵn (việc, đồi, ngày), người dùng chọn người, ghi tiền khoán rồi bấm Lưu.
  - Gửi gì, không gửi gì: xem mục "Hỏi AI đọc nhật ký 12 tháng". Câu hỏi người dùng gõ thì gửi nguyên văn.
  - Thời tiết: AI chỉ nêu dự báo. **Ngưỡng gió, mưa để phun, tưới Hy chưa chốt**, không tự đặt.
  - Chạy khi bấm hỏi (không lưu), và tự gợi ý mỗi sáng thứ Hai từ 5 giờ (lưu mỗi tuần một bản), báo ở nút chuông tới hết tuần.

```mermaid
flowchart LR
  A[Gõ câu hỏi, hoặc sáng thứ Hai] --> B[Máy chủ gom số liệu, bỏ tên và tiền]
  B --> C[Gemini trả lời cho mọi đồi]
  C --> D[Máy chủ kiểm nguồn, tên thuốc, liều, ngày]
  D --> E[Mỗi đồi một việc]
  E -- Giao việc --> F[Phiếu điền sẵn, người dùng bấm Lưu]
```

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
- **Có sự cố mới thì điện thoại tự hiện tin**, kể cả khi đóng app (Hy chọn 28/12/2026). Bấm vào tin thì mở thẻ Sự cố.
- Mỗi máy tự bật ở Cài đặt. Chỉ người xem được sổ Sự cố mới bật được. Người vừa báo không nhận tin của chính mình.
- Đăng xuất hoặc bị thu quyền thì máy đó thôi nhận tin. Đúng người đó đăng nhập lại thì tự bật tiếp.
- Không gửi được tin thì sự cố vẫn lưu bình thường.

```mermaid
flowchart LR
  A[Bấm Lưu sự cố] --> B[Lưu vào sổ]
  B --> C{Ai xem được sổ, đã bật, không phải người báo}
  C --> D[Mã hóa, gửi qua Google, Apple hoặc Mozilla]
  D --> E[Điện thoại hiện tin]
  E -- bấm --> F[Thẻ Sự cố]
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
| Thông báo | Không có việc trễ và hàng sắp hết, vì Tổng quan đã có (Hy chốt 30/12/2026). Theo thứ tự: tiền quá hạn trả, sự cố chưa xử lý, việc hết hạn hôm nay, tiền sắp tới hạn trả, đồi đang cách ly thuốc, gợi ý tuần này của AI. Bấm một dòng thì mở đúng menu |
| Lịch sử, Việc gần nhất | Mỗi loại việc một dòng: lần gần nhất, ở đồi nào, mấy lần trong 30 ngày (tính cả hôm nay) |
| Lịch sử, Dòng thời gian | 50 việc mới nhất, gom theo ngày |
| Cài đặt | Cỡ chữ, Bản đồ vườn, báo sự cố về máy này, Người dùng, Nhóm quyền, Model AI, đổi mật khẩu, đăng xuất, kết nối máy chủ |

- Lịch sử lấy từ Nhật ký canh tác, bỏ dòng đã hủy. Ai không được xem nhật ký thì không có mục Lịch sử.
- Chỉ sự cố mới được gửi tin về điện thoại. Các mục khác chỉ hiện khi mở app.

### Không chia lô (Hy chốt 28/12/2026)

- Màn hình chỉ có đồi, không có lô. Giao việc, nhật ký, kho, chấm công nhân sự, ảnh sâu bệnh đều chọn đồi.
- Trong database, mỗi đồi vẫn có đúng một lô ngầm (`plots`), vì việc và nhật ký gắn theo `plot_id`. Thêm đồi thì app tự tạo lô ngầm.
- Bỏ tick "Đang canh tác" thì đồi đó không chọn được khi ghi việc mới, dữ liệu cũ vẫn còn.

### Chấm công nối với Đồi canh tác (28/12/2026)

```mermaid
flowchart TD
  A[Giao việc: ai, loại việc, đồi, ngày] --> B[Vào làm: thẻ đồi hiện tình trạng]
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
- Ngày trong nhật ký là ngày người cuối xong.
- Quản lý vườn, kỹ thuật: chấm Cả ngày hoặc Nửa ngày xong thì chọn thêm đồi và việc, một ngày ghi được nhiều đồi. Phần này chỉ để xem ai ở đâu: **không** đổi ngày công, lương và **không** tự ghi nhật ký.

### Tất cả các đồi (29/12/2026)

- Giao việc và chấm công nhân sự chọn được **Tất cả các đồi**. Trong database là `plot_id` trống.
- Nghĩa là **mọi đồi đang canh tác**, không gồm đồi đất rừng.
- Là **một việc**: mỗi người một khoản tiền, bấm Xong một lần, nhập phân thuốc một lần cho cả vườn, nhật ký **một dòng** ghi "Tất cả các đồi". App không chia tiền hay phân thuốc cho từng đồi.
- Lọc nhật ký theo đồi nào cũng thấy dòng này. Thẻ từng đồi, Tổng quan, Cẩm nang, ngày cách ly và lần phun trước đều tính việc này cho từng đồi.
- Phun tất cả các đồi thì so nhóm thuốc với lần phun trước của **mọi** đồi, trùng đồi nào cũng nhắc.
- Form tự ghi nhật ký và Nói AI chưa có lựa chọn này.

### Chi phí và Tài chính (28/12/2026, thêm sáu mục 29/12/2026)

**Mọi công thức tiền nằm ở [finance.md](finance.md).** Ở đây chỉ ghi luồng: ghi ở đâu, đi tới đâu.

```mermaid
flowchart LR
  TK[Tiền khoán: ứng, trả bớt, trả hết] --> CP[Chi phí]
  LG[Lương đã trả] --> CP
  NK[Nhập kho có giá] --> CP
  KH[Chi phí khác] --> CP
  NK -- mua chịu --> PT[Nợ: Còn phải trả]
  DAT[Tiền đất, tài sản, việc khác chưa trả] --> PT
  PT -- trả đất, tài sản --> TC[Sổ ghi trong Tài chính]
  PT -- trả tiền mua chịu --> TC
  PT -- trả việc khác --> KH
  CP -- trừ phần còn mua chịu --> Q[Quỹ: tiền mặt + ngân hàng]
  TC --> Q
  CP -- người trả hộ --> NO[Vườn nợ người trả hộ]
  TC -- người trả hộ --> NO
```

**Mỗi khoản tiền chỉ ghi một chỗ:**

| Việc | Ghi ở đâu | Đừng ghi thêm ở |
|---|---|---|
| Trả hoặc ứng cho thợ khoán | Tiền khoán, nút Ứng, trả bớt hoặc Trả hết | Chi phí khác, Tạm ứng |
| Trả lương nhân sự | Lương | Chi phí khác |
| Mua phân, thuốc, đồ vào kho | Kho, Nhập kho | Chi phí khác, Mua tài sản khác |
| Mua vật tư chưa trả tiền | Kho, Nhập kho, chọn Mua chịu | Còn phải trả (tự hiện) |
| Trả tiền mua chịu | Còn phải trả, nút Trả | Nhập kho lần nữa, Chi phí khác |
| Tiền đất, tài sản chưa trả hết | Còn phải trả, rồi bấm Trả mỗi lần | Sổ ghi, loại Mua đất |
| Góp vốn, vay, trả gốc, trả lãi | Sổ ghi | Chi phí khác |
| Khoản đã có trong app | Để nguyên trong app | File Excel sẽ nạp |
| Người góp trả hộ một món | Ngay ở món đó, chọn Người trả hộ | Ứng tiền túi |
| Người góp đưa tiền vào quỹ cho mượn | Sổ ghi, Ứng tiền túi | |
| Rút, nộp tiền ngân hàng | Sổ ghi, hai loại Rút và Nộp | |

Các ghi chú này hiện ngay trên form: chữ nhỏ, nghiêng, nhạt hơn chữ thường (lớp `.tip`). Thêm form tiền mới thì phải có ghi chú như vậy (Hy dặn 29/12/2026).

**Khoản vay:**

```mermaid
flowchart LR
  V[Ghi Vay tiền: ngày đáo hạn, lãi suất] --> L[Thẻ Nợ, khối Khoản vay]
  L -- còn 30 ngày --> N[Thông báo ở Tổng quan]
  N -- còn 7 ngày --> G[Nhắc gấp]
  G -- quá hạn --> D[Màu đỏ cho tới khi trả hết]
  L -- nút Trả gốc --> T[Ghi Trả nợ gốc, đã chọn sẵn khoản vay]
  T -- trả đủ --> H[Hết nhắc, nằm trong mục Đã trả xong]
```

- Đáo hạn rồi vay lại: ghi Trả gốc cho khoản cũ, rồi ghi một khoản Vay tiền mới. Không sửa khoản cũ.
- Khoản còn phải trả có ngày hẹn cũng nhắc theo đúng luật 30 ngày, 7 ngày. Chỉ nhắc trong app, chưa gửi tin về điện thoại. Ai không được xem Tài chính thì không thấy.

**Trả thợ nhiều đợt:**

- Có tiền khoán rồi thì ứng hoặc trả bớt được, kể cả khi việc chưa xong.
- Việc đã xong mà trả đủ thì tự thành Đã thanh toán. Việc chưa xong mà trả đủ thì vẫn chờ bấm Xong việc.
- Đã thanh toán thì khóa, không xóa được lần trả. Chưa thanh toán thì xóa được lần trả ghi nhầm.
- Không giảm tiền khoán xuống dưới số đã trả. Việc đã có lần trả thì phải xóa các lần trả trước mới xóa được việc.

**Sửa khoản đã ghi:**

- Chi phí khác, khoản ghi trong Tài chính và Còn phải trả sửa được khi có quyền Sửa. Số cũ, số mới nằm trong `audit_logs`.
- Khoản do bấm Trả ở Còn phải trả tạo ra, và khoản vay đã có lần trả gốc, thì sửa được số tiền nhưng không đổi loại.
- Phiếu kho vẫn chỉ hủy, không sửa. Phiếu mua chịu đã trả một phần thì phải xóa lần trả trước mới hủy được.

**Nạp Excel (29/12/2026):** mỗi tháng Hy điền tiếp vào file Excel rồi nạp cả file vào app.

```mermaid
flowchart LR
  F[Chọn file Excel] --> D[App đọc trang Sổ thu chi]
  D --> X{Xem trước từng dòng}
  X -- dòng mới --> C[Chọn sẵn]
  X -- giống khoản đã có trong app --> K[Không chọn sẵn, Hy tự tick]
  X -- dòng lỗi --> S[Báo lý do, sửa file rồi nạp lại]
  X -- đã nạp trước đây --> B[Bỏ qua]
  C --> L[Bấm Lưu]
  K --> L
  L -- Chi phí vườn --> CP[Chi phí khác]
  L -- loại khác --> TC[Sổ ghi]
```

- Chưa bấm Lưu thì chưa ghi gì. Lưu thì vào hết hoặc không dòng nào.
- App nhận ra dòng đã nạp theo **nội dung của dòng**. Vì vậy dòng đã nạp mà cần sửa thì sửa trong app, đừng sửa trong Excel: sửa trong Excel thì app coi là dòng mới và tính thêm lần nữa.
- Dòng đã nạp rồi sửa hoặc xóa trong app thì nạp lại file cũng không quay lại.
- Khoản đã ghi trong app (tiền khoán, lương, nhập kho, chi phí) thì đừng ghi thêm vào Excel. Dòng cùng ngày, cùng số tiền với khoản đã có thì app cảnh báo và không chọn sẵn.
- Trả nợ gốc nạp từ Excel trừ vào tổng nợ gốc, nhưng chưa gắn vào khoản vay nào. Muốn hết nhắc đáo hạn thì sửa khoản đó trong app và chọn khoản vay.
- Cần quyền Thêm của cả Tài chính và Chi phí khác.

**Sổ ghi (Hy chốt 29/12/2026):**

- Gồm **mọi** tiền vào, tiền ra: khoản ghi trong Tài chính, tiền khoán, lương, mua vật tư, chi phí khác. Vật tư mua chịu chỉ hiện khi trả người bán.
- Xếp theo ngày như nhật ký, lọc theo tháng hoặc năm, tiền vào, tiền ra, loại.
- Khoản ghi ở menu khác thì trong Sổ ghi chỉ để xem, có nút mở đúng chỗ đã ghi để sửa. Chỉ khoản ghi trong Tài chính mới xóa được ở đây.
- Người không có quyền xem Tiền khoán thì chỉ thấy tổng tiền thợ từng ngày. Không có quyền xem Lương thì chỉ thấy một dòng tổng lương của tháng, đặt ở ngày trả cuối. Không hiện tên, để cổ đông không biết lương từng người.
- Khoản nợ trả xong nằm trong mục Đã trả xong của thẻ Nợ, bấm mới mở.

**Ai thấy gì:**

- Tài chính (ba thẻ Tổng quan, Sổ ghi, Nợ) chỉ Hy và cổ đông góp vốn. Cổ đông chỉ xem.
- Người không được xem Lương thì trang Chi phí không có dòng Lương, tổng cũng không gồm lương.
- **Xuất Excel** theo tháng: Tổng kết, Thu chi vốn, Góp vốn, Nợ vay, Chi phí khác, Vật tư, Nhân công. Người bấm không được xem màn hình nào thì file không có trang đó. Bảng chia phần chi phí cần cả quyền Lương.

### Ảnh sâu bệnh (28/12/2026)

- Chụp ảnh, chọn đồi, ghi dấu hiệu, xem lại. AI (Gemini) chỉ nêu bệnh nghi ngờ và cách kiểm tra lại, không nêu tên thuốc.
- Ảnh được thu nhỏ trên máy trước khi gửi, vị trí GPS trong ảnh bị bỏ.
- 30/12/2026: AI nêu bệnh nghi ngờ, Hy hoặc quản lý vườn bấm **Đúng, Sai, Chưa rõ** và ghi bệnh thật. Ảnh đã rõ bệnh gửi kèm lần hỏi sau. Chi tiết: [sau-benh.md](sau-benh.md).

### Đồi canh tác, Nhật ký và Hỏi AI (Hy chốt 30/12/2026)

- Thẻ mỗi đồi chủ yếu cho xem **số cây** và **tuổi cây**, hai số to nhất trên thẻ. Bấm số cây thì mở Sổ cây. Tuổi cây app tự tính từ tháng trồng.
- Cây chết, trồng dặm ghi ở Sổ cây; sự cố ở Sự cố; bệnh đã rõ ở Sâu bệnh. Không chép lại sang Nhật ký.
- **Không có nút Cẩm nang trên thẻ đồi**, tuổi cây cũng không mở Cẩm nang. Hy muốn xem thì tự mở menu AI Cẩm nang.
- Dưới hai số là việc hôm nay và dòng nhật ký gần nhất. Bấm dòng nhật ký thì mở Nhật ký của đúng đồi đó.
- **Nhật ký canh tác là nơi lưu chuyện đã làm để sau này Hỏi AI.** Việc giao xong thì tự ghi, việc khác thì ghi tay. Ghi thiếu thì AI trả lời thiếu.
- AI đọc những gì: xem bảng ở mục "Hỏi AI đọc nhật ký 12 tháng" ngay bên dưới.
- **Không gửi** tên người, tiền, tọa độ. Ghi chú tự do trong nhật ký có thể có tên người nên không gửi.
- Việc AI gợi ý chỉ là phiếu giao việc điền sẵn, Hy bấm Lưu mới tính. Việc đó xong lại vào Nhật ký, lần hỏi sau AI biết.
- Ba thẻ theo thứ tự: Các đồi, Sự cố (kèm số chưa xử lý), Nhật ký. Sự cố không còn là menu riêng. Chỉ đổi chỗ trong menu, mã quyền vẫn là `incidents.reports`. Đường dẫn cũ vẫn mở được. Ai chỉ có quyền Sự cố vẫn thấy menu Đồi canh tác với một thẻ.

```mermaid
flowchart LR
  G[Giao việc] --> X[Bấm Xong việc] -- tự ghi --> N[(Nhật ký canh tác)]
  T[Ghi tay] --> N
  D[Đồi: số cây, tuổi cây] --> H[Hỏi AI trong AI Cẩm nang]
  N -- không tên, tiền, ghi chú --> H
  W[Thời tiết, dự báo] --> H
  V[Việc đã giao chưa xong] --> H
  H -- gợi ý --> P[Phiếu giao việc điền sẵn]
  P -- Hy bấm Lưu --> G
```

### Hỏi AI đọc nhật ký 12 tháng (Hy chốt 30/12/2026)

Hỏi được hai kiểu, cùng một ô: **nên làm gì** (AI gợi ý, có nút Giao việc) và **đã làm gì** (ví dụ "Đồi 1 bón phân lần cuối khi nào", chỉ trả lời, không có nút Giao việc).

**Gửi cho AI**

| Gửi gì | Lấy từ đâu | Lưu ý |
|---|---|---|
| Nhật ký 12 tháng: ngày, đồi, loại việc | `farm_logs`, lọc `done_on` | Bỏ dòng đã hủy (`cancelled_at`). Dòng "Tất cả các đồi" (`plot_id` trống) tính cho mọi đồi |
| Phân đã bón: tên phân | `stock_movements.farm_log_id` nối `supplies` | Không gửi giá, tiền, nơi mua |
| Thuốc đã phun: nhóm IRAC, FRAC và trị gì | `supplies.moa_groups`, `supplies.pests` | **Không gửi tên thuốc.** Chưa có nhóm thì gửi "chưa rõ nhóm" |
| Lần cuối của từng loại việc ở từng đồi | Máy chủ tính bằng SQL, tìm trong cả nhật ký, không giới hạn 12 tháng | AI chỉ đọc lại ngày này, không tự dò |
| Số cây đang sống, đã chết, cần dặm của từng đồi | `plots.tree_count`, `tree_changes`, view `tree_missing` | Đồi chưa nhập số cây thì gửi "chưa có số", không gửi số 0 |
| Tuổi cây, giai đoạn, việc đã giao chưa xong, thời tiết, dự báo | Như đang làm | |

**Không gửi:** tên người, tiền, tọa độ, vị trí cây, ghi chú tự do, ảnh.

**Luật trả lời**

- Ngày và con số do máy chủ tính sẵn. AI không tự cộng, không tự đếm, không đoán.
- Nhật ký không có thì trả lời "nhật ký chưa ghi", không nói là chưa làm. Vì có thể đã làm mà quên ghi.
- Hỏi chi tiết cũ hơn 12 tháng thì nói rõ AI chỉ đọc 12 tháng, mời mở Nhật ký.
- Đồi chưa canh tác thì không gợi ý việc.
- Vẫn chỉ nói nhóm thuốc và thời điểm, không tên thuốc, không liều lượng.
- Người hỏi chỉ được đọc thứ mình có quyền xem. Không có quyền Nhật ký thì máy chủ không đưa nhật ký vào câu hỏi.
- Gửi nhiều chữ hơn nên mỗi câu tốn lượt Gemini hơn trước. Dòng giống nhau (cùng ngày, cùng việc, nhiều đồi) thì gom một dòng.

```mermaid
flowchart TD
  Q[Hy hỏi] --> G[Máy chủ gom: nhật ký 12 tháng, lần cuối, số cây, tuổi cây, thời tiết]
  G --> L[Bỏ tên người, tiền, ghi chú, tên thuốc]
  L --> A[Gemini trả lời]
  A --> C{Hỏi kiểu nào}
  C -- đã làm gì --> R[Trả lời ngày, việc, đồi]
  C -- nên làm gì --> P[Mỗi đồi một việc, có nút Giao việc]
```

Test: `backend/tests/farm_guides_advice.rs`.

### Tổng quan điện thoại (Hy chốt 30/12/2026)

- Menu đáy 3 nút: Tổng quan, Nói AI (tròn, ở giữa), Chấm công. Bỏ trang Thêm. Đồi, Kho, Chi phí, Tài chính, AI Cẩm nang nằm ở hàng biểu tượng trên Tổng quan. Ô nào không có quyền thì ẩn.
- Người không có quyền Tổng quan (như cổ đông) thì nút đầu vẫn là Thêm, để còn vào Cài đặt và đăng xuất.
- **Người làm** = đếm mỗi người một lần: thợ khoán đã vào làm mà chưa xong, cộng người làm tháng hôm nay được chấm cả ngày hoặc nửa ngày.
- Bấm Việc trễ thì mở phần trễ hạn. Bấm Sắp hết hàng thì mở danh sách sắp hết.
- Bấm một đồi trên bản đồ thì hiện ai đang làm gì, nút Mở đồi và Giao việc. Bấm Việc nên làm thì mở phiếu giao việc điền sẵn đồi và việc.
- Mỗi thứ chỉ có một chỗ. **Thông báo không có việc trễ và hàng sắp hết** (cả máy tính), vì Tổng quan đã có.

### Cài đặt nằm ở góc phải Tổng quan (Hy chốt 30/12/2026)

- **Bỏ Cài đặt khỏi menu trái.** Mở bằng nút thứ ba trong viên thuốc góc phải trên của Tổng quan (Thông báo, Lịch sử, Cài đặt).
- Pop-up có đủ mọi thứ, theo thứ tự: Cỡ chữ và Bản đồ vườn, Báo sự cố về máy này, Người dùng, Nhóm quyền, Model AI, tài khoản (Đổi mật khẩu, Đăng xuất), kết nối máy chủ. Không còn dòng "Tất cả cài đặt" và trang Cài đặt riêng. `/settings` cũ chuyển về Tổng quan, mở sẵn pop-up này.
- Người dùng, Nhóm quyền, Model AI vẫn là trang riêng và vẫn theo quyền. Ai không có quyền thì không thấy dòng đó. Bấm Quay lại thì về pop-up Cài đặt.
- **Ai không có quyền Tổng quan** (như cổ đông) thì menu trái vẫn có Cài đặt, nếu không sẽ không đăng xuất được.

### Cỡ chữ (Hy chốt 30/12/2026)

- Pop-up Cài đặt, khối đầu tiên: **Nhỏ, Vừa, Lớn**. Bấm là đổi ngay, không cần Lưu. Mặc định Vừa.
- Nhớ trên từng máy (`localStorage`), không lưu theo tài khoản. Ai cũng đổi được, không cần quyền.
- Đổi cỡ chữ gốc của thẻ `html`: Nhỏ 90%, Vừa 100%, Lớn 115%. Vì vậy cỡ chữ và khoảng cách phải dùng `rem`.

### Sâu bệnh tới Thư viện (Hy chốt 30/12/2026)

```mermaid
flowchart TD
  A[Chụp ảnh, AI nêu bệnh nghi ngờ] --> B{Người ở vườn kiểm tra}
  B -- Chưa rõ --> W[Nằm ở Chờ kiểm tra]
  B -- Đúng, hoặc Sai rồi chọn bệnh thật --> C[Đã rõ bệnh]
  C --> D[Cách xử lý theo tài liệu] --> GV[Phiếu giao việc điền sẵn]
  C --> E[Ghi kết quả: cây ra sao, đã làm gì, nhóm thuốc]
  E -- Khỏi, Có đỡ --> TV[Thư viện, mục bệnh đó: Vườn mình đã làm]
  E -- Không đỡ --> K[Chỉ lưu ở ảnh, không vào Thư viện]
```

- Cách xử lý chỉ nói **việc cần làm và nhóm thuốc**, không tên thuốc, không liều. Lấy từ cùng nội dung với Thư viện.
- Ghi kết quả bắt buộc: cây ra sao, đã làm gì, nhóm thuốc hoặc "Không dùng thuốc".
- Đổi tên bệnh sau khi đã ghi kết quả: hỏi lại rồi xóa kết quả cũ, để không nằm nhầm bệnh trong Thư viện.
- Xóa ảnh thì kết quả trong Thư viện mất theo, màn hình báo trước khi xóa.
- Thư viện ghi rõ đây là kinh nghiệm của vườn, tách khỏi phần theo tài liệu.
- Phun thuốc vẫn ghi ở Nhật ký để trừ kho và tính cách ly. Kết quả xử lý không trừ kho lần nữa.
- **Thư viện chỉ về cây sầu riêng.** Không dùng ảnh hay nội dung của cây khác, kể cả khi có ghi chú. Không có thì để "Chưa có ảnh".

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
| Chấm công, thợ khoán | [danh-sach-ngay.md](danh-sach-ngay.md) | `labor/attendance` | `labor/attendance` |
| Tiền công | [viec-khoan.md](viec-khoan.md) | `labor/work_orders` | `labor/work-orders` |
| Người làm tháng, Lương | [nhan-su-luong.md](nhan-su-luong.md) | `labor/staff`, `labor/salaries` | `shared/staff-days`, `labor/staff`, `shared/salaries`, `labor/salaries` |
| Chi phí, Nhân công, Vật tư | [chi-phi-tai-chinh.md](chi-phi-tai-chinh.md) | `finance/*` | `finance/*` |
| Tài chính: Tổng quan, Sổ ghi | [finance.md](finance.md), [chi-phi-tai-chinh.md](chi-phi-tai-chinh.md) | `capital/ledger` | `capital/overview`, `capital/ledger` |
| Tài chính: Nợ | như trên | `capital/payables` | `capital/payables` |
| Tiền từ đâu, nhãn hạn trả | [finance.md](finance.md) | `src/shared/money_source.rs` | `shared/money-source`, `shared/due-badge` |
| Thư viện | [thu-vien.md](thu-vien.md) | Nội dung nằm trong FE; "Vườn mình đã làm" ở `pests/diagnoses` | `pests/library`, `shared/pest-library` |
| Sâu bệnh | [sau-benh.md](sau-benh.md) | `pests/diagnoses` | `pests/diagnoses` |
| Cẩm nang | [cam-nang.md](cam-nang.md) | `farm/guides` | `farm/guides` |
| Sự cố | [su-co.md](su-co.md) | `incidents/reports` | `incidents/reports` |
| Tin về điện thoại | [su-co.md](su-co.md) | `src/push/` (ngoài `modules/`) | `services/push.service.ts`, `shared/push-toggle` |
| Nói AI, Model AI | [noi-ai.md](noi-ai.md) | `ai/assistant`, `settings/ai_models` | `ai/assistant`, `settings/ai-models` |
| Tổng quan, thời tiết | [tong-quan-thoi-tiet.md](tong-quan-thoi-tiet.md) | `overview`, `weather` | `overview`, `weather` |
| Quyền | [dang-nhap-phan-quyen.md](dang-nhap-phan-quyen.md) | `settings`, `auth/screen.rs` | `settings` |

### Muốn sửa thì sửa ở đâu

| Muốn đổi | Sửa hàm hoặc file này | Test phải chạy |
|---|---|---|
| Hỏi AI đọc những gì, câu dặn AI | `farm/guides/advice/`: gom ở `service.rs`, câu dặn ở `prompt.rs`, kiểm câu trả lời ở `read.rs`; SQL nhật ký ở `farm/farm_logs/repo.rs` | `farm_guides_advice.rs`, `farm-guides.spec.ts` |
| Kết quả xử lý bệnh, "Vườn mình đã làm" | `pests/diagnoses/service.rs`, `module/outcome-box`, `shared/pest-library/success-list` | `pests_diagnoses.rs`, `pests-diagnoses.spec.ts`, `pests-library.spec.ts` |
| Phòng bệnh, chăm sóc theo năm, năm đang mở sẵn | `pests/library/prevention.data.ts`, `care.data.ts` (`CURRENT_YEAR`) | `pests-library.spec.ts` |
| Cỡ chữ | `shared/text-size/` | `text-size.service.spec.ts`, `settings-menu.spec.ts` |
| Đếm Người làm | `overview/dashboard/service.rs` | `overview_dashboard.rs` |
| Khi nào gửi tin sự cố, nội dung tin | `create` trong `incidents/reports/service.rs` | `backend/tests/push.rs` |
| Thư viện: dấu hiệu, cách chữa, ảnh | `shared/pest-library/library.data.ts`, `public/library/` | `library.data.spec.ts`, `pests-library.spec.ts` |
| AI đoán bệnh: câu dặn, tên bệnh, lọc tên thuốc | `pests/diagnoses/prompt.rs`, `VI.pests.diseases` | `pests_diagnoses.rs`, `pests-diagnoses.spec.ts` |
| Gửi kèm mấy ảnh vườn, chọn ảnh nào | `MAX_SAMPLES` trong `pests/diagnoses/service.rs`, `list_samples` trong `repo.rs` | `pests_diagnoses.rs` |
| Ai nhận tin về điện thoại | `list_viewers` trong `backend/src/push/repo.rs` | `backend/tests/push.rs` |
| Nút bật, tắt tin trên máy | `services/push.service.ts`, `shared/push-toggle` | `push.service.spec.ts` |
| Số cây cần dặm, chỗ nào chưa dặm | View `tree_missing` (đổi thì tạo migration mới), `add_tree_change` trong `farm/plots/service.rs` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Tình trạng thợ khoán: chưa vào làm, quá hạn, ngày 2/3 | `attendance.view.ts`, `shared/day-state.ts`; việc nào hiện: `list_assignments` trong `labor/attendance/repo.rs` | `attendance.view.spec.ts`, `labor_attendance.rs`, `labor-attendance.spec.ts` |
| Tổng Cần trả ở Tiền công | `wages` trong `labor/work_orders/service.rs` | `labor_work_orders.rs`, `labor-work-orders.spec.ts` |
| Nút Thêm người, nghỉ hẳn, làm lại | `shared/add-person`, `shared/staff-days`; BE: `labor/staff/service.rs` | `labor_staff.rs`, `labor-staff.spec.ts` |
| Trang nào gộp vào thẻ nào | `mergedInto` trong `app-core/router.ts` | `app-core.spec.ts` |
| Cách tính lương, trừ ngày nghỉ, chia theo số ngày | `salary_amount` trong `labor/salaries/service.rs` | `backend/tests/labor_staff.rs` |
| Nửa ngày tính bao nhiêu công | Câu SQL `list` trong `labor/staff/repo.rs` | `backend/tests/labor_staff.rs` |
| Thêm loại ngày công (ví dụ nghỉ phép) | `DayStatus` trong `labor/staff/model.rs`, `CHECK` của `staff_days` (migration mới), `shared/staff-days/staff.type.ts`, `VI.staff.status` | `labor_staff.rs`, `labor-staff.spec.ts` |
| Khi nào tự ghi nhật ký, ai chung một việc | `log_finished` trong `labor/work_orders/service.rs`, `lock_group` trong `repo.rs` | `backend/tests/labor_farm_logs.rs` |
| Việc nào phải hỏi phân thuốc | `needs_supplies` trong `farm/farm_logs/model.rs` | `backend/tests/labor_farm_logs.rs` |
| Ô hỏi phân thuốc khi xong việc | `shared/finish-box`, `shared/supplies-used` (form nhật ký cũng dùng) | `labor-attendance.spec.ts`, `farm-logs.spec.ts` |
| Đồi, lô ngầm, số cây, năm trồng, đang canh tác | `farm/plots/service.rs`, màn hình `farm/plots/process` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Việc cho tất cả các đồi | FE: `shared/hill-pipe.ts`, `isAtHill` trong `overview/dashboard/dashboard.view.ts`. BE: các câu SQL có `plot_id IS NULL` trong `farm/farm_logs/repo.rs`, `farm/guides/repo.rs` | `medicine_groups.rs`, `labor_staff.rs`, `labor-attendance.spec.ts` |
| Ô tiền khoán khi thêm người | `set_first_amount` trong `labor/work_orders/service.rs`, `attendance/module/worker-picker` | `labor_attendance.rs`, `labor-attendance.spec.ts` |
| Thẻ đồi hiện hôm nay ai làm gì | `hillToday` trong `farm/plots/plots.view.ts` | `plots.view.spec.ts`, `farm-plots.spec.ts` |
| Nhân sự ở đồi nào, làm gì | `add_work` trong `labor/staff/service.rs`, `shared/staff-days/day-works` | `labor_staff.rs`, `labor-staff.spec.ts` |
| Thêm loại việc trên đồi | `FarmLogKind` (BE), `shared/farm-work.ts`, `VI.farmLogs.kinds`, `CHECK` của `farm_logs`, `work_orders`, `staff_day_works` (migration mới) | `farm_logs.rs`, `labor_farm_logs.rs` |
| Tổng chi phí gồm những gì | `summary` trong `finance/expenses/service.rs` | `backend/tests/finance.rs` |
| Tiền còn trong quỹ, loại nào là vào, là ra | `is_income` trong `capital/ledger/model.rs`, `summary_until` trong `service.rs`; FE: `ledger.type.ts`. Thêm loại thì thêm `CHECK` của `capital_entries` (migration mới) | `backend/tests/finance.rs`, `finance.spec.ts` |
| Tiền mặt, ngân hàng còn bao nhiêu | View `money_moves` (đổi thì tạo migration mới), `accounts` trong `capital/ledger/repo.rs` | `backend/tests/money.rs` |
| Vườn nợ ai tiền trả hộ | `list_member_debts` trong `capital/ledger/repo.rs` | `backend/tests/money.rs` |
| Nhắc trước hạn mấy ngày | `DUE_NOTICE_DAYS` trong `overview/dashboard/service.rs`; nhắc gấp: `shared/due-badge/due-badge.ts` | `money.rs`, `overview-dashboard.spec.ts` |
| Còn phải trả: trả vào đâu, chặn trả quá | `pay`, `check_not_overpaid` trong `capital/payables/service.rs` | `money.rs`, `finance.spec.ts` |
| Mua chịu lúc nhập kho | `create_for_receipt` trong `capital/payables/service.rs`, `warehouse/stock/receive` | `money.rs`, `warehouse-stock.spec.ts` |
| Ứng, trả thợ nhiều đợt | `pay` trong `labor/work_orders/service.rs`, `work-orders/module/payments` | `money.rs`, `labor-work-orders.spec.ts` |
| Chữ nhắc không ghi hai lần | `VI.capital.tips`, `VI.payables`, các khóa `...Tip` trong `vi.ts`; kiểu chữ: `.tip` trong `styles.scss` | Playwright của màn hình đó |
| Nạp Excel: đọc cột nào, dòng nào là trùng, là lỗi | `capital/ledger/import.rs`, bảng `capital_import_rows`; FE: `capital/ledger/import` | `money.rs`, `finance.spec.ts` |
| File Excel tháng có trang nào, cột nào | `capital/ledger/report.rs` | `backend/tests/finance.rs` |
| Tiền vật tư đã dùng theo đồi | `list_used` trong `warehouse/stock/repo.rs` | `backend/tests/finance.rs` |
| Cách tính "Còn nợ" của thợ | `list_worker_reports` trong `labor/work_orders/repo.rs` | `backend/tests/finance.rs` |
| Thành tiền, thực trả tiền khoán | `labor/work_orders/service.rs` | `backend/tests/labor_work_orders.rs` |
| Khi nào nhắc trùng nhóm thuốc | `repeatedGroups` trong `shared/farm-work.ts`, `list_last_sprays` trong `farm/farm_logs/repo.rs` | `farm-work.spec.ts`, `backend/tests/medicine_groups.rs` |
| Thêm hoạt chất vào bảng IRAC, FRAC | Migration mới thêm dòng vào `moa_ingredients` | `backend/tests/medicine_groups.rs` |
| Giao lại chép những gì | `labor/attendance/process/process.ts`, `list_coworkers` trong `labor/work_orders/repo.rs` | `labor-attendance.spec.ts` |
| Gợi ý việc theo Cẩm nang | `suggestions` trong `farm/guides/service.rs` | `backend/tests/farm_guides.rs` |
| Cộng trừ số cây | `farm/plots/service.rs`, màn hình `farm/plots/trees` | `backend/tests/farm_plots.rs`, `farm-plots.spec.ts` |
| Nền bản đồ: ảnh vệ tinh hay hình vẽ, canh ảnh | `dashboard/module/farm-map/farm-imagery.ts`, `shared/map-style/` | `farm-imagery.spec.ts`, `overview-dashboard.spec.ts` |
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

- Hy đã chọn **không làm**: âm lịch và tiết khí ở Tổng quan, kiểm kê kho, 4 đài thời tiết.
- Nơi lưu ảnh sâu bệnh khi đưa lên mạng (hiện lưu trong database).
- Chia chi phí chung theo đồi, chi phí trên mỗi ha, hạn mức mỗi tháng.
- Ngưỡng gió, mưa để gợi ý phun hoặc tưới.
- Tạm ứng lương, thưởng, trừ tiền, nghỉ phép có lương của nhân sự.
- Có tách quyền bấm trả tiền khỏi quyền điền tiền hay không.
