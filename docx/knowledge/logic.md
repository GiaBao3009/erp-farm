# Ngữ cảnh và luồng logic của app

**Liên quan:** toàn bộ `backend/src/modules/`, `frontend/src/app/app-core/`
**Cập nhật:** 2026-12-28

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
| Quản lý | Những màn hình Hy tick trong Cài đặt | Tài chính, trừ khi Hy cho |
| Tổ trưởng | Chấm công: danh sách ngày | **Mọi số tiền** |
| Cổ đông (nhóm "Cổ đông góp vốn" có sẵn) | Tài chính, chỉ xem, xem hết mọi khoản | Các menu còn lại |

Quyền chặn ở BE. API không trả tiền cho người không có quyền, không chỉ ẩn trên màn hình.

## 3. Menu

| Menu | Bên trong |
|---|---|
| Tổng quan | Bản đồ vườn, việc hôm nay, thời tiết. Bấm khối thời tiết thì mở trang Thời tiết |
| Đồi canh tác | Đồi và lô, Nhật ký canh tác |
| Kho | Vật tư, nhập, xuất, sổ kho |
| Chấm công | Danh sách ngày, Tiền khoán |
| Chi phí | Chi phí, Nhân công, Tài chính |
| AI Sâu bệnh | Chụp ảnh, lịch sử. Nằm cuối menu |

Thời tiết không có trong menu.

## 4. Dữ liệu chảy qua các phần

```mermaid
flowchart LR
  CC[Chấm công: thêm người, việc] --> TK[Tiền khoán: điền tiền, xong việc, trả tiền]
  NK[Nhật ký canh tác] -- tự trừ kho --> KHO[Kho]
  TK -- tiền đã trả, theo ngày trả --> CP[Chi phí]
  KHO -- tiền mua, theo ngày nhập --> CP
  KHAC[Chi phí khác tự ghi] --> CP
  TK -- từng thợ theo tháng --> NC[Nhân công]
  TC[Tài chính: vốn, vay, lãi] -. không cộng vào .-> CP
```

Chi phí **không chép** tiền công và tiền vật tư sang bảng của mình. Mỗi lần xem thì cộng lại từ Tiền khoán và Kho, nên sửa ở gốc là tổng đổi theo.

## 5. Các luật Hy đã chốt

### Tiền khoán (27/12/2026)

- Mỗi việc là của một thợ, có tiền riêng. Tổ trưởng ghi người và việc trước, giám đốc điền tiền sau.
- Thành tiền: trọn gói là số nhập vào; theo số lượng hoặc diện tích là khối lượng x đơn giá.
- Trạng thái: chưa xong ⇄ đã xong → đã trả. Trả rồi thì khóa.
- Thực trả = thành tiền - số trừ. Số trừ và lý do do người trả tự nhập, app không tự trừ.

### Kho (28/12/2026)

- Tiền hàng còn trong kho tính theo nhập trước xuất trước. Ghi giá của 1 đơn vị.
- Báo sắp hết khi số còn lại xuống dưới mức Hy tự đặt. Không theo dõi hạn dùng.
- Phiếu ghi sai thì hủy, không sửa.

### Nhật ký canh tác (28/12/2026)

- Ghi nhật ký có dùng vật tư thì tự trừ kho. Hủy nhật ký thì hàng trở lại kho.
- Ngày hết cách ly = ngày phun + số ngày cách ly của thuốc.

### Chi phí (28/12/2026)

- Xem theo ngày, tháng, năm.
- **Tổng = tiền công đã trả + vật tư mua về kho + chi phí khác.**

| Phần | Tính số nào | Tính vào ngày nào |
|---|---|---|
| Nhân công | Thực trả | Ngày bấm trả tiền |
| Vật tư | Số lượng x giá mua của từng phiếu nhập, trừ phiếu đã hủy | Ngày nhập kho |
| Chi phí khác | Số tiền tự ghi, kèm "Mua cái gì" | Ngày chi |

- Tiền lãi vay **không** cộng vào chi phí.
- Phiếu nhập chưa ghi giá thì không cộng được, app báo có bao nhiêu phiếu như vậy.

### Nhân công theo tháng (28/12/2026)

Mỗi thợ một dòng:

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
| Đồi, lô | [doi-va-lo.md](doi-va-lo.md) | `farm/plots` | `farm/plots` |
| Nhật ký canh tác | [nhat-ky-canh-tac.md](nhat-ky-canh-tac.md) | `farm/farm_logs` | `farm/farm-logs` |
| Kho | [kho-vat-tu.md](kho-vat-tu.md) | `warehouse/stock` | `warehouse/stock` |
| Danh sách ngày | [danh-sach-ngay.md](danh-sach-ngay.md) | `labor/attendance` | `labor/attendance` |
| Tiền khoán | [viec-khoan.md](viec-khoan.md) | `labor/work_orders` | `labor/work-orders` |
| Chi phí, Nhân công, Tài chính | [chi-phi-tai-chinh.md](chi-phi-tai-chinh.md) | `finance/*` | `finance/*` |
| AI Sâu bệnh | [sau-benh.md](sau-benh.md) | `pests/diagnoses` | `pests/diagnoses` |
| Tổng quan, thời tiết | [tong-quan-thoi-tiet.md](tong-quan-thoi-tiet.md) | `overview`, `weather` | `overview`, `weather` |
| Quyền | [dang-nhap-phan-quyen.md](dang-nhap-phan-quyen.md) | `settings`, `auth/screen.rs` | `settings` |

## 7. Chưa chốt, đừng tự làm

- Dịch vụ AI nhận diện sâu bệnh, và nơi lưu ảnh khi đưa lên mạng (hiện lưu trong database).
- Chia chi phí chung theo đồi, chi phí trên mỗi ha, hạn mức mỗi tháng.
- Ngưỡng gió, mưa để gợi ý phun hoặc tưới.
- Có tách quyền bấm trả tiền khỏi quyền điền tiền hay không.
