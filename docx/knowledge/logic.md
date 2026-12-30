# Ngữ cảnh và luồng logic của app

**Liên quan:** toàn bộ `backend/src/modules/`, `frontend/src/app/app-core/`
**Cập nhật:** 2026-12-30

> Đọc file này trước khi viết code nghiệp vụ. Đây là bản tóm tắt những gì Hy đã chốt và các phần nối với nhau ra sao. Chi tiết từng phần nằm ở file riêng ghi trong mục 6. **Cách tính tiền nằm ở [finance.md](finance.md).**
> Luồng sắp làm, chưa có trong app, nằm ở mục 8.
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
| Tổng quan | Bản đồ vườn, việc hôm nay, thời tiết. Bấm khối thời tiết thì mở trang Thời tiết. Góc trên có 3 nút mở pop-up: Thông báo, Lịch sử, Cài đặt |
| Đồi canh tác | Các đồi (có sổ cây, nút mở Cẩm nang của đồi), Nhật ký canh tác |
| Kho | Vật tư, nhập, xuất, sổ kho |
| Chấm công | **Một trang**, không trả tiền: người làm tháng ở trên, thợ khoán ở dưới. Hy chốt 30/12/2026 |
| Chi phí | Ba thẻ: Chi phí, Tiền công (tiền khoán và lương), Vật tư. Hy chốt 30/12/2026 |
| Tài chính | Ba thẻ: Tổng quan (số chính), Sổ ghi (mọi tiền vào, tiền ra theo ngày), Nợ (khoản vay, còn phải trả, tiền trả hộ). Hy chốt 29/12/2026 |
| Sự cố | Hư hỏng, chuyện cần sửa: chưa xử lý, đã xử lý |
| AI Cẩm nang | Hai thẻ: Cẩm nang (mở trước, có ô hỏi AI), Sâu bệnh (chụp ảnh, lịch sử). Nằm cuối menu. Hy chốt gộp 29/12/2026 |

- Thời tiết không có trong menu.
- Tiền công, Lương, Nhân công chỉ đổi chỗ trong menu, đường dẫn và mã quyền vẫn là `labor/work-orders`, `labor/salaries`, `finance/labor-costs`. Trang Lương từng tháng và Nhân công theo thợ mở bằng chữ ở cuối thẻ Tiền công; ai chỉ có quyền một trong các trang đó thì trang đó tự hiện thành thẻ (`mergedInto` trong `router.ts`).
- Cẩm nang chỉ đổi chỗ trong menu, đường dẫn và mã quyền vẫn là `farm/guides`. Mục menu đang mở tìm theo module (`findArea` trong `app-core/router.ts`), không theo phần đầu của đường dẫn.
- **Nói AI** là nút riêng màu xanh, không phải một mục menu.
- Điện thoại: dưới đáy chỉ có 4 nút Tổng quan, Đồi, Chấm công, Thêm. Các mục còn lại nằm trong trang Thêm. Hy đã cho **bỏ nút dấu cộng**, đừng thêm lại.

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
  - Menu tên **AI Cẩm nang**, hai thẻ: Cẩm nang (mở trước), Sâu bệnh. Không có thẻ AI Tư vấn riêng, Hy cho gộp vào Cẩm nang.
  - Đầu trang Cẩm nang có một ô hỏi. **Hỏi một câu, AI trả lời cho mọi đồi đang canh tác** (số đồi lấy theo dữ liệu, gọi AI một lần cho cả vườn). Bên dưới vẫn là Cẩm nang từng đồi, dùng được khi chưa có khóa Gemini.
  - Mỗi đồi một việc nên làm nhất: vì sao, khi nào, nguồn "Theo Cẩm nang" hoặc "AI gợi ý, chưa kiểm chứng". **Nguồn do máy chủ quyết định:** việc phải có thật trong giai đoạn của đồi đó mới ghi "Theo Cẩm nang".
  - Không có việc thì nói không cần làm, không hiện nút. Việc đang có người làm thì ghi đã giao. Đồi chưa chọn giai đoạn thì nhắc chọn trước.
  - Không nói tên thuốc, không nói liều. AI lỡ nói thì máy chủ bỏ câu trả lời của đồi đó.
  - AI **không tự giao việc**. Giao việc chỉ mở phiếu điền sẵn (việc, đồi, ngày), người dùng chọn người, ghi tiền khoán rồi bấm Lưu.
  - Gửi cho Gemini: tuổi cây, giai đoạn, thời tiết và dự báo, nhật ký gần đây, việc đã giao chưa xong, số sự cố chưa xử lý, phân và nhóm thuốc còn trong kho. **Không gửi** tên người, số điện thoại, tiền, tọa độ, ghi chú tự do. Lời kể sự cố cũng không gửi vì có thể có tên người. Câu hỏi người dùng gõ thì gửi nguyên văn.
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
| Thông báo | Theo thứ tự: việc trễ hạn, tiền quá hạn trả, sự cố chưa xử lý, việc hết hạn hôm nay, tiền sắp tới hạn trả, đồi đang cách ly thuốc, vật tư sắp hết, gợi ý tuần này của AI. Bấm một dòng thì mở đúng menu |
| Lịch sử, Việc gần nhất | Mỗi loại việc một dòng: lần gần nhất, ở đồi nào, mấy lần trong 30 ngày (tính cả hôm nay) |
| Lịch sử, Dòng thời gian | 50 việc mới nhất, gom theo ngày |
| Cài đặt | Người đang đăng nhập, bật báo sự cố về máy này, đổi mật khẩu, đăng xuất, tất cả cài đặt |

- Lịch sử lấy từ Nhật ký canh tác, bỏ dòng đã hủy. Ai không được xem nhật ký thì không có mục Lịch sử.
- Chỉ sự cố mới được gửi tin về điện thoại. Các mục khác chỉ hiện khi mở app.

### Không chia lô (Hy chốt 28/12/2026)

- Màn hình chỉ có đồi, không có lô. Giao việc, nhật ký, kho, chấm công nhân sự, ảnh sâu bệnh đều chọn đồi.
- Trong database, mỗi đồi vẫn có đúng một lô ngầm (`plots`), vì việc và nhật ký gắn theo `plot_id`. Thêm đồi thì app tự tạo lô ngầm.
- Bỏ tick "Đang canh tác" thì đồi đó không chọn được khi ghi việc mới, dữ liệu cũ vẫn còn.

### Đồi canh tác dùng để làm gì (Hy chốt 30/12/2026)

Hy: "mục này quản lý chủ yếu tuổi cây, và số cây. Và lưu lại nhật ký để sau này hỏi AI là chủ yếu". **App chưa đổi, chờ Hy duyệt bản mẫu.**

- Thẻ mỗi đồi: **số cây** và **tuổi cây** là chính. Diện tích, tháng trồng là dòng phụ.
- **Không đặt nút Cẩm nang trên thẻ đồi**, tuổi cây cũng không dẫn sang Cẩm nang. Muốn xem thì vào menu AI Cẩm nang. Luật này thay cho nút mở Cẩm nang làm ngày 29/12/2026.
- **Nhật ký là nơi giữ lịch sử của vườn** để AI đọc. Việc khoán xong thì tự ghi vào nhật ký, việc khác thì ghi tay. Không ghi một việc hai lần.
- Cây chết, trồng dặm ghi ở Sổ cây; sự cố ở Sự cố; bệnh đã rõ ở Sâu bệnh. Không chép lại sang Nhật ký.

```mermaid
flowchart LR
  CC[Chấm công: người cuối bấm Xong việc] -- tự ghi --> NK[Nhật ký từng đồi]
  TAY[Ghi nhật ký bằng tay] --> NK
  SC[Sổ cây: chết, trồng dặm] --> CAY[Số cây đang sống]
  TT[Tháng trồng] --> TUOI[Tuổi cây]
  NK --> AI[Hỏi AI trong Cẩm nang]
  TUOI --> AI
  CAY -. chưa gửi, chờ Hy duyệt .-> AI
```

Hiện AI đọc nhật ký tới đâu: 50 dòng mới nhất, mỗi dòng chỉ có ngày, loại việc, đồi. Phần muốn thêm nằm ở mục 7.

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
| Thư viện sâu bệnh | [thu-vien.md](thu-vien.md) | Không có, nội dung nằm trong FE | `pests/library` |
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
| Khi nào gửi tin sự cố, nội dung tin | `create` trong `incidents/reports/service.rs` | `backend/tests/push.rs` |
| Thư viện: dấu hiệu, cách chữa, ảnh | `pests/library/library.data.ts`, `public/library/` | `library.data.spec.ts`, `pests-library.spec.ts` |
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

- AI đọc nhật ký kỹ hơn (Claude đề xuất 30/12/2026, **chờ Hy duyệt**): gửi thêm tên phân và nhóm thuốc đã dùng, số cây sống, chết, cần dặm; đọc cả 12 tháng thay vì 50 dòng; trả lời được câu hỏi về chuyện đã làm. Vẫn không gửi tên người, tiền, ghi chú tự do.
- AI đọc nhật ký rồi khuyên: Hy muốn có **sau này**, chỉ nói nhóm thuốc và thời điểm, không nêu tên thuốc, không nêu liều.
- Hy đã chọn **không làm**: âm lịch và tiết khí ở Tổng quan, kiểm kê kho, 4 đài thời tiết.
- Nơi lưu ảnh sâu bệnh khi đưa lên mạng (hiện lưu trong database).
- Chia chi phí chung theo đồi, chi phí trên mỗi ha, hạn mức mỗi tháng.
- Ngưỡng gió, mưa để gợi ý phun hoặc tưới.
- Tạm ứng lương, thưởng, trừ tiền, nghỉ phép có lương của nhân sự.
- Có tách quyền bấm trả tiền khỏi quyền điền tiền hay không.

## 8. Đợt sắp làm: luồng mới (30/12/2026)

> **Chưa có trong app.** Đọc mục này trước khi viết code đợt tới. Làm xong phần nào thì chuyển luật đó lên mục 3, 5, 6 rồi xóa khỏi đây.
> **Hy yêu cầu**: Hy đã nói rõ, còn chờ xem bản mẫu lần cuối. **Đề xuất**: Claude đưa ra, Hy chưa trả lời, đừng làm trước.

### 8.1. Danh sách và tình trạng

| Phần | Tình trạng |
|---|---|
| Tổng quan điện thoại gọn, Nói AI nằm trong menu đáy, menu đáy tối đa 3 đến 4 nút | Hy yêu cầu |
| Menu đáy 3 nút: Tổng quan, Nói AI, Chấm công. Bỏ trang Thêm | Theo bản mẫu, chờ Hy duyệt |
| Đầu trang có biểu tượng và tên Quản lý vườn, cao khoảng 104px | Hy yêu cầu |
| Không để mục trùng nhau ở Tổng quan | Hy yêu cầu |
| Sự cố vào Đồi canh tác. Thứ tự thẻ: Các đồi, Sự cố, Nhật ký | Hy yêu cầu |
| Thẻ đồi: số cây, tuổi cây là chính, bỏ nút Cẩm nang (mục 5) | Hy yêu cầu |
| Cách xử lý sâu bệnh đúng thì lưu vào Thư viện | Hy yêu cầu |
| Thư viện thêm ảnh, phòng bệnh, chăm sóc theo năm. Chỉ về cây sầu riêng | Hy yêu cầu |
| Cài đặt có Cỡ chữ: Nhỏ, Vừa, Lớn. Chữ không tràn viền | Hy yêu cầu, chờ xem bản mẫu |
| Máy tính: Cài đặt gộp vào cụm viên thuốc góc phải trên, bỏ khỏi cột trái | Hy yêu cầu, chờ xem bản mẫu |
| Cụm viên thuốc hiện ở mọi màn trên máy tính | Đề xuất, đi kèm dòng trên |
| Hiện "Cách xử lý" trong Sâu bệnh | **Chưa duyệt**, Hy nói còn góp ý |
| Cách đếm mới của "Người làm" | Đề xuất |
| Dòng "Nhật ký gần nhất" trên thẻ đồi | Đề xuất |
| AI đọc nhật ký kỹ hơn (mục 7) | Đề xuất |

### 8.2. Đi lại trong app trên điện thoại

```mermaid
flowchart TD
  M[Mở app] --> Q{Có quyền xem Tổng quan?}
  Q -- có --> TQ[Tổng quan]
  Q -- không --> DAU[Màn đầu tiên được xem]
  DAU --> THEM[Nút đầu menu đáy là Thêm: các mục được xem, Cài đặt]
  TQ --> TT[Dòng thời tiết: trang Thời tiết]
  TQ --> SO[Ba con số]
  SO -- Người làm --> CC[Chấm công]
  SO -- Việc trễ --> CCT[Chấm công, tới phần quá hạn]
  SO -- Sắp hết hàng --> KHO[Kho, bật sẵn bộ lọc Sắp hết]
  TQ --> LUOI[Hàng biểu tượng: Đồi, Kho, Chi phí, Tài chính, AI Cẩm nang]
  TQ --> BD[Bấm một đồi trên bản đồ: hiện ngay bên dưới ai đang làm gì]
  BD --> MD[Mở đồi]
  BD --> GV[Form Giao việc điền sẵn đồi]
  TQ --> NL[Việc nên làm] --> GV2[Form Giao việc điền sẵn đồi, việc]
```

- Mục nào không có quyền thì ẩn. **Người không có quyền Tổng quan** (ví dụ cổ đông) vẫn phải có đường vào Cài đặt để đăng xuất, nên với họ giữ nút Thêm.
- Máy tính: người không có quyền Tổng quan vẫn thấy cụm viên thuốc, chỉ còn nút Cài đặt. Người không xem được Nhật ký thì không có nút Lịch sử.
- Không có quyền giao việc thì bấm Việc nên làm mở Cẩm nang của đồi đó.
- Mỗi thứ chỉ có một chỗ ở Tổng quan: Chấm công ở menu đáy; Thời tiết, Cài đặt ở đầu trang; Sự cố, Nhật ký ở trong Đồi. Danh sách từng đồi gộp vào bản đồ.
- Trên điện thoại, Thông báo không lặp việc trễ và vật tư sắp hết, vì đã có ba con số.
- Nói AI nằm giữa menu đáy, bỏ nút nổi. Không có quyền Nói AI thì ẩn nút này.
- **Đếm "Người làm"** (đề xuất): mỗi người một lần = thợ khoán đã vào làm mà chưa xong việc + người làm tháng hôm nay được chấm cả ngày hoặc nửa ngày. Hiện app đếm số dòng việc: một người hai việc bị tính 2, chưa vào làm vẫn tính, người làm tháng không tính.

### 8.3. Sự cố nằm trong Đồi canh tác

- Chỉ đổi chỗ trong menu. Đường dẫn `/incidents/reports` và mã quyền `incidents.reports` giữ nguyên, nên tin đẩy và Nói AI không phải sửa.
- Thẻ Sự cố hiện số chưa xử lý. Báo mới thì tăng, bấm Đã xử lý thì giảm.
- Mở `/incidents` phải tự chuyển vào Sự cố. `redirectToArea` tìm theo mục menu, bỏ mục Sự cố mà không sửa hàm này thì bị đưa sang Cài đặt.

### 8.4. Sâu bệnh tới Thư viện

```mermaid
flowchart TD
  A[Chụp ảnh, AI nêu bệnh nghi ngờ] --> B{Người ở vườn kiểm tra}
  B -- Chưa rõ --> W[Nằm ở Chờ kiểm tra]
  B -- Đúng, hoặc Sai rồi chọn bệnh thật --> C[Đã rõ bệnh]
  C --> D[Cách xử lý theo tài liệu, chưa duyệt] --> GV[Form Giao việc điền sẵn]
  C --> E[Ghi kết quả: cây ra sao, đã làm gì, nhóm thuốc]
  E -- Khỏi, Có đỡ --> TV[Thư viện, mục bệnh đó: Vườn mình đã làm]
  E -- Không đỡ --> K[Chỉ lưu ở ảnh, không vào Thư viện]
```

- Ghi kết quả bắt buộc: cây ra sao, đã làm gì, nhóm thuốc hoặc "Không dùng thuốc". Chỉ ghi nhóm IRAC, FRAC, không ghi tên thuốc hay liều.
- Sửa tên bệnh sau khi đã ghi kết quả: hỏi lại rồi xóa kết quả cũ, để không nằm nhầm bệnh trong Thư viện.
- Xóa ảnh thì kết quả trong Thư viện mất theo, phải báo trước khi xóa.
- Thư viện ghi rõ đây là kinh nghiệm của vườn, tách khỏi phần theo tài liệu.
- Phun thuốc vẫn ghi ở Nhật ký để trừ kho và tính cách ly. Kết quả xử lý không trừ kho lần nữa.
- Chăm sóc theo năm: đánh dấu "đang ở đây" theo tuổi cây từng đồi, không ghi cứng năm 2.

### 8.5. Sửa ở đâu

| Phần | FE (`frontend/src/app/app-core/`) | BE (`backend/src/modules/`) | Test |
|---|---|---|---|
| Menu đáy, bỏ Thêm, Sự cố vào Đồi | `router.ts` (`MENU`, `redirectToArea`), `app-core.html`, `app-core.ts`, `app-core.scss` | Không | `app-core.spec.ts`, `incidents-reports.spec.ts`, `ai-assistant.spec.ts` |
| Đầu trang, ba con số, hàng biểu tượng | `overview/dashboard/module/phone-summary`, `top-menu`, `main` | Không | `overview-dashboard.spec.ts` |
| Bấm đồi hiện ai đang làm gì | `overview/dashboard/module/farm-map` (đã có khối chọn đồi), `jobNote` trong `phone-summary.ts` | Không | `overview-dashboard.spec.ts` |
| Thông báo không lặp trên điện thoại | `listNotices` trong `dashboard.view.ts` | Không | `dashboard.view.spec.ts` |
| Mở Kho lọc sẵn Sắp hết | `warehouse/stock/get-list` nhận tham số trên đường dẫn | Không | `warehouse-stock.spec.ts` |
| Đếm Người làm | Đọc số từ máy chủ | `overview/dashboard/service.rs` | `overview_dashboard.rs` |
| Thẻ đồi | `farm/plots/get-list`, `module/hill-today` | `farm/plots`, chỉ khi có dòng Nhật ký gần nhất | `farm-plots.spec.ts` |
| Cài đặt vào cụm viên thuốc | Chuyển `overview/dashboard/module/top-menu` ra `shared/` để `app-core.html` dùng ở mọi màn, bỏ `settings-link`; điện thoại vẫn chỉ hiện ở Tổng quan | Không. Thông báo lấy từ `/api/overview/dashboard`, chỉ gọi khi có quyền | `app-core.spec.ts`, `settings-menu.spec.ts`, `overview-dashboard.spec.ts` |
| Cỡ chữ | `shared/text-size` (mới, làm giống `shared/map-style`), `settings/menu/main` (ai cũng thấy, không cần quyền Tổng quan), pop-up Cài đặt ở Tổng quan, `styles.scss` | Không | `settings-menu.spec.ts`, thêm phép dò chữ tràn ở mức Lớn |
| Kết quả xử lý, Vườn mình đã làm | `pests/diagnoses`, `pests/library` | `pests/diagnoses`, migration mới | `pests_diagnoses.rs`, `pests-diagnoses.spec.ts`, `pests-library.spec.ts` |
| AI đọc nhật ký kỹ hơn | `farm/guides/module/ask-box` | `farm/guides/advice/service.rs`, `prompt.rs`, `read.rs` | `farm_guides_advice.rs` |

Thử mức Lớn (118%) trên app ngày 30/12/2026, ba chỗ phải sửa khi làm Cỡ chữ: nút "Chụp nhãn, tự điền" ở `warehouse/stock/supply` (390px), ba con số ở Tổng quan (768px), nút Chỉ đường che nhãn đồi trên bản đồ (390px).

Thứ tự nên làm: menu và Sự cố, rồi Tổng quan, thẻ đồi, Thư viện, kết quả xử lý, cuối cùng là AI đọc nhật ký.
