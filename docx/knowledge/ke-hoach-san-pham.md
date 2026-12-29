# Kế hoạch sản phẩm: app quản lý vườn sầu riêng

**Liên quan:** `AGENTS.md`, `frontend/**`, `backend/**`
**Nguồn:** kế hoạch Hy chốt ngày 27/12/2026 cho bản React + Supabase. Nghiệp vụ giữ nguyên, công nghệ đổi sang Angular + Rust + PostgreSQL.
**Cập nhật:** 2026-12-27

Vườn sầu riêng khoảng 10 ha, 5 quả đồi, vùng Cát Tiên. Trồng khoảng 2 năm rưỡi, chưa có trái nên chưa có doanh thu. App chỉ dùng cho vườn này, không cần tách dữ liệu nhiều vườn.

## 1. Mục tiêu và người dùng

Hai vấn đề cốt lõi: (1) khó kiểm soát chi phí chăm sóc, gồm tiền công và vật tư; (2) quên lịch phun, tưới, làm cỏ theo từng lô.

| Người dùng | Được làm gì | Giới hạn |
|---|---|---|
| Hy, chủ vườn | Xem tình hình, ghi chi phí, trả tiền khoán, xem mọi số tiền | |
| Tổ trưởng | Nhập ai làm gì ở đâu, chấm giờ vào và về, báo xong việc, chụp ảnh | **Không thấy tiền** |
| Người góp vốn | Xem trang Tài chính (Hy chốt 28/12/2026) | Chỉ xem |
| Nhân công | Không đăng nhập, tổ trưởng ghi thay | |

Ba vai trò trên là 3 nhóm quyền, quản trị tự tạo và tick quyền trong app (Cài đặt → Nhóm quyền). Chỉ quản trị tạo tài khoản, không cho tự đăng ký.

Quyền phải chặn ở BE: API không trả số tiền cho tổ trưởng, không chỉ ẩn trên FE.

Môi trường dùng: ngoài trời nắng nên chữ to, tương phản cao. Sóng yếu nên phải lưu tạm được khi mất mạng.

## 2. Tính năng

App có các phần: Tổng quan (bấm khối thời tiết để mở Thời tiết), Đồi canh tác, Kho, Chấm công, Chi phí, Tài chính, AI Cẩm nang, Cài đặt. Luật đã chốt nằm ở `logic.md`, khác với file này thì theo `logic.md`.

### Giai đoạn 1

1. **Chấm công và việc khoán** (làm trước nhất)
   - Tổ trưởng nhập danh sách của ngày: ai, làm việc gì, ở lô nào, từ ngày tới ngày. Việc còn trong hạn thì hôm sau người đó tự có mặt.
   - Tổ trưởng chấm giờ vào, giờ về, có thể nhiều lượt trong ngày. App lưu giờ lúc bấm. Không đếm công, không cộng giờ.
   - **Mỗi người một khoản tiền khoán.** Tổ trưởng nhập trước không có tiền, giám đốc điền sau. Tính trọn gói, theo số lượng hoặc theo diện tích, làm tròn tới 1 đồng.
   - Tới hạn mà chưa xong là chưa đủ. App chỉ báo trễ, giám đốc tự nhập số trừ và lý do khi trả.
   - Xong việc là trả tiền. **Trả rồi thì khóa.** Chụp ảnh khi xong (chưa làm).
   - Các ý trên Hy chốt ngày 27/12/2026, thay cho cách cũ là tổ trưởng nhận cả khoản rồi tự chia.
2. **Ghi chi phí**
   - Nhóm: phân bón, thuốc, nhân công, điện nước, sửa máy. Tiền khoán tự vào nhóm nhân công.
   - Mỗi khoản gắn với lô hoặc là chi phí chung. Xem tổng tiền công và vật tư theo lô, theo tháng.
3. **Vốn và chi phí chăm sóc**
   - Số đầu kỳ theo nhóm: mua đất, chi phí quản lý, đầu tư chăm sóc, tài sản khác. Chăm sóc trước đây chỉ có một con số tổng.
   - Chi phí chăm sóc theo đồi, tháng, nhóm và trên mỗi ha.
   - Chi phí chung tự chia theo diện tích.
   - Hạn mức chăm sóc mỗi tháng cho cả vườn, báo khi đạt 80%.
   - Tiền còn lại đủ chăm sóc thêm bao nhiêu tháng, theo mức chi gần đây.
   - Bảng cân đối sử dụng vốn và nguồn vốn, giữ bố cục file Excel của Hy.
4. **Thời tiết tại vườn:** hiện tại, 24 giờ tới, những ngày tới, gợi ý có nên phun hay tưới.
5. **Nhật ký canh tác** theo lô: việc đã làm, vật tư đã dùng, thời gian cách ly. Tự trừ kho (Hy chốt 28/12/2026).
6. **Lịch việc theo lô:** phun, tưới, làm cỏ, bón, lặp theo số ngày. Màn hình chính hiện việc hôm nay và việc trễ. Tick xong thì tự ghi nhật ký và tính ngày kế tiếp.
7. **Đồi:** bắt đầu với 5 đồi, không chia lô (Hy chốt 28/12/2026, chi tiết ở [doi-va-lo.md](doi-va-lo.md)). Đồi đã có dữ liệu thì ẩn, không xóa hẳn. Chỗ nào trong kế hoạch ghi "lô" thì hiểu là đồi.
8. **Nhật ký chỉnh sửa và xuất Excel.**
9. **Kho vật tư** (Hy đưa lên làm sớm ngày 28/12/2026): nhập kho, xuất dùng theo đồi, sổ kho, báo sắp hết, tiền hàng theo nhập trước xuất trước. Không theo dõi hạn dùng.

### Giai đoạn 2

- Sơ đồ lô tương tác.
- Theo dõi số cây chết, số cây trồng dặm theo lô.
- Thu hoạch, doanh thu, lãi lỗ theo vụ: chỉ làm khi vườn sắp có trái.
- Cảnh báo thời tiết và lịch việc qua Zalo Bot, nếu hạn mức miễn phí còn đúng khi làm.

## 3. Luồng thao tác

Việc hằng ngày tối đa 2 đến 3 lần chạm, không tính lúc gõ số. App nhớ lô, việc, đơn giá lần trước.

- Người mới: Chấm công → Thêm người → chọn người, việc, lô → Lưu
- Người đã có trong danh sách: Chấm công → Vào làm, chiều bấm Về
- Ghi chi phí: Ghi chi phí → chọn nhóm, nhập số tiền → Lưu
- Ghi nhật ký: Đồi canh tác → Nhật ký canh tác → Ghi nhật ký → chọn đồi và việc → Lưu

## 4. Dữ liệu

Tên bảng là đề xuất, chốt khi viết migration.

| Dữ liệu | Bảng | Nối với | Module (FE và BE) |
|---|---|---|---|
| Người dùng | `users`, `sessions` | Việc khoán, nhật ký | `settings/users` |
| Nhóm quyền | `permission_groups`, `permission_group_users`, `permission_group_screens` | Người dùng | `settings/permission-groups` |
| Khu vườn, vị trí GPS | `farms` | Đồi | `settings/farm-info` |
| Đồi: tên, diện tích | `hills` | Khu vườn | `farm/plots` |
| Lô: diện tích, số cây, năm trồng, đang dùng/ẩn | `plots` | Đồi | `farm/plots` |
| Thợ thuê: chỉ lưu tên | `workers` | Việc khoán | `labor/attendance` |
| Việc khoán của một thợ: việc, ngày, tiền, trạng thái trả, số trừ | `work_orders` | Thợ, lô, ảnh | `labor/work-orders`, `labor/attendance` |
| Giờ vào, giờ về | `attendances` | Việc khoán | `labor/attendance` |
| Nhật ký canh tác | `farm_logs` | Lô, người dùng | `farm/farm-logs` |
| Lịch việc: số ngày lặp, ngày kế tiếp | `task_schedules` | Lô, nhật ký canh tác | `farm/task-schedules`, `overview/dashboard` |
| Vốn và số đầu kỳ: nhóm, số tiền, ngày chốt | `opening_balances` | Chi phí | `capital/ledger` |
| Chi phí: nhóm, số tiền, ngày | `expenses` | Lô hoặc chi phí chung, việc khoán | `finance/expenses` |
| Vật tư, số còn lại | `supplies` | Sổ kho | `warehouse/stock` |
| Sổ kho: nhập, xuất, giá mua | `stock_movements` | Vật tư, lô, người dùng | `warehouse/stock` |
| Ảnh | `photos` | Việc khoán | `labor/work-orders` |
| Nhật ký chỉnh sửa: ai sửa, số cũ, số mới | `audit_logs` | Mọi bảng trên | `settings/audit-logs` |

## 5. Giao diện

- Theo mẫu Hy gửi (27/12/2026): thẻ kính mờ bo tròn, nền loang, thanh biểu tượng bên trái, bảng chia cột. Màu cây cỏ. Danh sách dạng bảng, nút Hủy và Lưu ở góc phải dưới.
- **Web trước**, mỗi màn hình có bố cục riêng cho máy tính, máy tính bảng, điện thoại. Thêm được ra màn hình chính (PWA). Nút trên điện thoại cao từ 48px.
- Chỉ tiếng Việt. Chữ nằm trong `frontend/src/app/shared/i18n/vi.ts`.

## 6. Công nghệ: plan cũ đổi thành gì

| Phần | Plan cũ | Hiện tại |
|---|---|---|
| Giao diện | React | Angular 22, PWA |
| Dữ liệu | Supabase | PostgreSQL, truy cập qua BE Rust |
| Đăng nhập, phân quyền | Supabase Auth | Tự viết trong BE |
| Lưu ảnh | Supabase Storage | **Chưa chốt** |
| Lưu tạm khi mất mạng | Có | Có, lưu ở trình duyệt, gửi lại khi có sóng |
| Đưa lên mạng | Cloudflare, miễn phí | Hiện tại dùng gói miễn phí (Hy chốt 27/12/2026). Đề xuất: Cloudflare (FE), Render (BE), Neon (DB) |

App cũ (thư mục `app-that`) không nằm trong repo này.

BE cần tính trước cho việc gửi lại khi có sóng: mỗi lần ghi từ FE kèm một mã duy nhất, gửi trùng thì không tạo thêm bản ghi.

## 7. Thứ tự làm và trạng thái

Xong mỗi bước thì dừng để Hy kiểm tra.

- [x] Khung FE: menu 6 phần, giao diện chung, PWA
- [x] Khung BE: kết nối PostgreSQL, Docker Compose cho máy dev
- [x] Đăng nhập bằng số điện thoại, phân quyền theo nhóm (Xem/Thêm/Sửa/Xóa từng màn hình)
- Đăng nhập Google, Facebook: **bỏ** (Hy chốt 27/12/2026), chỉ quản trị tạo tài khoản. Tự lấy lại mật khẩu khi quên: để sau
- [x] Đồi, đã bỏ phần lô (tên và diện tích đang là tạm, chờ Hy nhập)
- [x] Chấm công: danh sách ngày, giờ vào và về, tiền khoán từng người
- [x] Làm lại giao diện mọi màn hình theo mẫu Hy gửi (chờ Hy xem)
- Phần tính tiền: Hy cho làm lại ngày 28/12/2026, theo cách tính trong `logic.md`
- [x] Kho vật tư: nhập, xuất, sổ kho, tiền hàng (chờ Hy xem)
- [ ] Chụp ảnh khi xong việc (chờ chốt nơi lưu ảnh)
- [x] Chi phí theo ngày, tháng, năm; nhân công từng thợ theo tháng (chờ Hy xem)
- [x] Nhân sự làm thường xuyên: chấm công theo ngày, lương tháng hoặc lương ngày (chờ Hy xem)
- [x] Nhật ký canh tác, tự trừ kho (chờ Hy xem)
- [x] Nhập tiền khoán từng người lúc thêm người, chọn được Tất cả các đồi (chờ Hy xem)
- [x] Chấm công nối Đồi canh tác: thẻ đồi hiện ai đang làm gì, xong việc khoán thì tự ghi nhật ký (chờ Hy xem)
- [ ] Lịch việc theo lô
- [x] Tài chính: danh sách thu chi vốn, nợ gốc còn lại (chờ Hy xem). Hạn mức: chưa làm
- [x] Tài chính menu riêng, tiền còn trong quỹ, xuất Excel tháng; thẻ Vật tư trong Chi phí (29/12/2026, chờ Hy xem)
- [x] Sâu bệnh: chụp ảnh, lịch sử (chờ Hy xem)
- [ ] Sâu bệnh: nối dịch vụ AI (chờ Hy chọn)
- [ ] Hỏi AI trong Cẩm nang, gợi ý sáng thứ Hai (code xong 30/12/2026, chưa đưa vào app, chưa thử với Gemini thật)
- [x] Tổng quan: bản đồ vườn, người và việc hôm nay, giao diện theo Mẫu 3 (chờ Hy xem)
- [x] Điện thoại 4 nút, trang Thêm, giao diện chữ to nhỏ và màu sắc (chờ Hy xem)
- [x] Cẩm nang theo giai đoạn cây (chờ Hy xem và duyệt nội dung)
- [x] Kho: ảnh, nhóm thuốc IRAC, FRAC, nhắc trùng nhóm (chờ Hy xem)
- [x] Giao việc kèm vật tư dự kiến, ảnh, nút Giao lại (chờ Hy xem)
- [x] Menu Sự cố, sổ cây chết và trồng dặm (chờ Hy xem)
- [x] Nói AI, chụp hóa đơn, chọn model (chờ Hy tạo khóa Gemini để thử thật)
- [x] Tổng quan: pop-up Thông báo, Lịch sử, Cài đặt (chờ Hy xem)
- [x] Sự cố mới tự hiện tin trên điện thoại (chờ app có https để thử trên máy thật)
- [x] Sổ cây ghi vị trí, ảnh cây chết, danh sách chỗ cần dặm (chờ Hy xem)
- [ ] AI đọc nhật ký rồi khuyên nhóm thuốc và thời điểm (để sau)
- [ ] Thời tiết: đã có hiện tại và 3 ngày tới. Còn gợi ý phun, tưới (chờ Hy cho ngưỡng gió, mưa)
- [ ] Nhật ký chỉnh sửa trên giao diện, xuất Excel (việc ghi lại chỉnh sửa làm cùng từng bảng, ngay từ đầu)
- [ ] Lưu tạm khi mất mạng (đã có cho giờ vào và về, còn các form khác)
- [ ] Phân quyền chi tiết: các chức danh, ai được bấm trả tiền. Tổ trưởng thì đã tách được: chỉ cấp "Danh sách ngày", màn hình này không có tiền
- [ ] Chạy thử 1 tuần tại vườn với 1 đến 2 người, rồi đưa lên mạng
- [ ] Giai đoạn 2

Đạt khi: số tiền trong app khớp sổ tay cả tuần, và ghi khi mất sóng không bị mất.

## 8. Mẫu Excel tổng kết tháng (đề xuất, Hy chưa duyệt)

- **Trang 1, Tổng kết:** tổng tiền khoán, đã trả, còn nợ; cộng theo lô, loại việc, thợ.
- **Trang 2, Chi tiết:** Thợ | Việc | Lô | Từ ngày | Đến ngày | Cách tính | Khối lượng | Đơn vị | Đơn giá | Thành tiền | Trừ | Thực trả | Đã trả hay còn nợ | Ngày trả | Ghi chú.

## 9. Còn chờ Hy

**Số liệu**
- Diện tích từng đồi. (Tọa độ GPS Hy đã gửi 27/12/2026, chỉ để trong cấu hình máy chủ.)
- Gió và mưa tới mức nào thì không phun, không tưới.
- Hạn mức chăm sóc mỗi tháng.
- File Excel bảng cân đối vốn.

**Công thức** (Hy hẹn chốt khi làm phần chi phí, chưa chốt thì không code)
- Chi phí chung chia theo diện tích đồi hay lô: plan cũ ghi cả hai. Lô đã ẩn có được tính không?
- "Mức chi gần đây" là trung bình mấy tháng?
- Làm tròn tiền thế nào khi chia không hết?

**Phân quyền**
- Hy chọn làm xong các màn hình rồi mới chia quyền tiếp, vì sẽ còn các chức danh như giám đốc kỹ thuật, trưởng kỹ thuật.
- Ai có quyền Sửa ở màn hình Tiền khoán đều bấm trả tiền được. Có tách riêng không thì chốt lúc đó.

**Hạ tầng**
- FE và BE phải chạy chung tên miền (Cloudflare chuyển `/api` sang BE), nếu không cookie đăng nhập sẽ không gửi được.
- Gói miễn phí có giới hạn: Render ngủ sau 15 phút, mở lại chờ khoảng 1 phút; Neon có 1 GB và DB cũng tự ngủ. Muốn chạy ổn định thì xem lại VPS sau.
- Ảnh lưu ở đâu. Dù ở đâu cũng thu nhỏ ảnh trước khi gửi.
- Sao lưu dữ liệu hằng ngày ra đâu.

## 10. Lưu ý

Các mục dưới lấy từ plan cũ, chưa kiểm tra lại. Kiểm tra trước khi làm phần liên quan.

- **Thời tiết:** dùng MET Norway (giấy phép CC BY 4.0, phải ghi nguồn, dự báo 10 ngày, không thấy có độ ẩm đất). Open-Meteo miễn phí chỉ cho mục đích phi thương mại, cần hỏi họ trước khi dùng. BE gọi API thời tiết, không gọi từ FE.
- **Độ ẩm đất** từ dự báo là số ước tính, không phải đo tại lô.
- **iPhone:** không gửi dữ liệu ngầm được, chỉ gửi khi mở app. Thông báo đẩy cần iOS 16.4 trở lên và phải thêm app ra màn hình chính.
- **Dữ liệu cá nhân:** tên, số điện thoại, ảnh có mặt người làm. Hy yêu cầu chấm giờ vào và về (27/12/2026), chỉ lưu tên và giờ. Không theo dõi GPS, chụp kết quả công việc thay vì chụp người. Cần kiểm tra Luật 91/2025/QH15 trước khi lưu dữ liệu thật.
- **Zalo:** Zalo Bot miễn phí 3 bot, 50 người mỗi bot, 3.000 tin mỗi tháng (theo bài viết bên thứ ba). Telegram bị yêu cầu chặn tại Việt Nam từ tháng 5/2025 nên không dùng.
