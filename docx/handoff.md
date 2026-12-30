# Handoff

> Cập nhật cuối mỗi phiên/task. Agent tiếp theo (Claude / Codex / Antigravity) đọc file này đầu tiên.

**Cập nhật:** 2026-12-30 · **Bởi:** Claude

## Đang làm

- **30/12/2026:** Đợt sắp làm: Tổng quan điện thoại gọn, Sự cố vào Đồi canh tác, thẻ đồi, lưu cách xử lý vào Thư viện. **Mới có bản mẫu, chưa có trong app, chờ Hy duyệt.** Luồng, tình trạng từng phần và chỗ cần sửa: mục 8 của `knowledge/logic.md`.
- **30/12/2026:** Thẻ Thư viện cạnh Sâu bệnh: 17 mục, ảnh mẫu có ghi tác giả, cách chữa theo tài liệu. Không có migration, không có API. Xem `knowledge/thu-vien.md`. Hy đã duyệt đưa vào app, **chưa đẩy GitHub**. Phần "Cách xử lý" trong Sâu bệnh Hy chưa duyệt, mới có ở bản mẫu.
- **30/12/2026:** Sâu bệnh: AI đoán bệnh, ghi bệnh thật, gửi kèm ảnh vườn đã rõ bệnh. Migration `20261230110000`. AI thật chưa thử vì chưa có khóa Gemini. Quản lý vườn cần tick quyền Sửa ở "AI Cẩm nang: chụp, hỏi AI". Xem `knowledge/sau-benh.md`. **Hy đã duyệt 30/12/2026, chưa đẩy GitHub**.
- **30/12/2026:** Hỏi AI trong Cẩm nang, gợi ý sáng thứ Hai ở nút chuông, đổi tên menu **AI Sâu bệnh** thành **AI Cẩm nang**. Hai migration `20261230100000`, `20261230101000`. Ghép chung với Chấm công ở nhánh `feat/cham-cong-ai-cam-nang`. Chưa có khóa thì chưa thử được với Gemini thật. Xem `knowledge/cam-nang.md`.
- **30/12/2026:** Chấm công còn một trang, thợ khoán theo hạn việc, một nút Thêm người; tiền khoán và lương chuyển sang Chi phí, thẻ Tiền công; lương tháng chia theo số ngày khi vào hoặc nghỉ hẳn giữa tháng. Migration `20261230090000`. Nhóm quyền cũ muốn cho nghỉ hẳn thì tick thêm Xóa ở "người làm tháng". Luật: mục 5 của `knowledge/logic.md`, mục 8 của `knowledge/design.md`. **Chưa đẩy GitHub.**
- **29/12/2026:** Cẩm nang và Sâu bệnh gộp vào menu **AI Cẩm nang**, hai thẻ, thẻ đồi có nút mở Cẩm nang. **Hy đã duyệt.**
- **29/12/2026:** Tài chính chia ba thẻ Tổng quan, Sổ ghi, Nợ. Sổ ghi gồm mọi tiền vào, tiền ra theo ngày. Không có migration. Xem mục 5 của `knowledge/logic.md`. **Hy đã duyệt.**
- **29/12/2026:** Bản đồ Tổng quan chọn được Ảnh vệ tinh Esri hoặc Hình vẽ trong Cài đặt, cần `ARCGIS_API_KEY`. Xem `knowledge/tong-quan-thoi-tiet.md`. **Hy đã duyệt, đã có khóa.**
- **29/12/2026:** Nút **Nạp Excel** trong Tài chính: xem trước từng dòng rồi mới lưu, nạp lại cả file không bị tính hai lần. Migration `20261229150000`. Đã thử với file thật, tổng khớp bảng cân đối. **Hy đã duyệt 29/12/2026.**
- **29/12/2026:** Sáu mục tiền: hạn vay và nhắc đáo hạn, trả thợ nhiều đợt, Còn phải trả (đất, vật tư mua chịu), sửa khoản đã ghi, tiền mặt và ngân hàng, người trả hộ ghi một lần. Migration `20261229130000`, mã quyền mới `capital.payables`. Công thức ở `knowledge/finance.md`, luồng ở mục 5 của `knowledge/logic.md`. **Hy đã duyệt 29/12/2026.**
- **29/12/2026:** Tài chính thành menu riêng: tiền còn trong quỹ, vào ra từng tháng, ai góp, còn nợ ai, xuất Excel. Chi phí có thêm thẻ Vật tư. Có migration mới, mã quyền `finance.capital` đổi thành `capital.ledger`. Xem mục 5 của `knowledge/logic.md`. **Chờ Hy xem.** Số liệu sổ Excel cũ nhập riêng trên máy Hy, không có trong repo.
- **29/12/2026:** Tháng trồng, tuổi cây, Cẩm nang tự chọn giai đoạn theo tuổi. Có migration 20261229103000. Thêm việc cho cây con theo năm (migration 20261229104000). Xem `knowledge/cam-nang.md`. **Hy đã duyệt.**
- **29/12/2026:** Tên đồi ở Đồi canh tác thành viên thuốc có hình cây bút, bấm vào để sửa đồi. Xem `knowledge/doi-va-lo.md`. **Chờ Hy xem.**
- **29/12/2026:** Thêm người có ô tiền khoán riêng từng người; giao việc và chấm công nhân sự chọn được Tất cả các đồi. Xem mục 5 của `knowledge/logic.md`. Có migration mới. **Chờ Hy xem.**
- **29/12/2026:** Sổ cây ghi vị trí và ảnh cây chết, danh sách chỗ chưa dặm, thẻ đồi hiện số cần dặm. Xem `knowledge/doi-va-lo.md`. **Chờ Hy xem.**
- **29/12/2026:** nhóm Quản trị sai mật khẩu nhiều lần không bị khóa, người khác vẫn khóa 15 phút. Xem `knowledge/dang-nhap-phan-quyen.md`.
- **28/12/2026:** có sự cố mới thì điện thoại tự hiện tin, nút bật trong Cài đặt. Xem `knowledge/su-co.md`. Cần app có https mới thử được trên điện thoại thật.
- 28/12/2026 (2a16b8e): giao diện điện thoại 4 nút, Cẩm nang, giao diện chữ to nhỏ, nhóm thuốc IRAC/FRAC, việc kèm vật tư và ảnh, Giao lại, Sự cố, Nói AI, sổ cây, pop-up góc trên Tổng quan.
- Máy nào chạy bản này lần đầu: chạy migration, vào Cài đặt tick quyền các màn hình mới (Cẩm nang, Sự cố, Nói AI, Model AI) cho từng nhóm. Muốn dùng AI thì điền `GEMINI_API_KEY`, xem `knowledge/noi-ai.md`.

- Vừa đưa giao diện mới (Mẫu 3) vào app: menu trắng bên trái, màn hình Tổng quan có bản đồ vườn, thời tiết thật từ MET Norway (`knowledge/tong-quan-thoi-tiet.md`). **Chờ Hy xem.** Máy nào chạy BE thì phải điền tọa độ vườn vào `backend/.env` mới có thời tiết.
- Vừa thêm menu **Kho** (`knowledge/kho-vat-tu.md`) và đổi tên menu Vườn thành **Đồi canh tác**. **Chờ Hy xem.**
- Vừa thêm **Nhật ký canh tác** trong menu Đồi canh tác (`knowledge/nhat-ky-canh-tac.md`), ghi xong tự trừ kho. **Chờ Hy xem.**
- Vừa thêm thẻ **Sâu bệnh** (chưa nối AI), menu **Chi phí** có 3 thẻ Chi phí, Nhân công, Tài chính. Thời tiết bỏ khỏi menu, mở từ Tổng quan. **Chờ Hy xem.**
- Vừa thêm thẻ **Nhân sự** và **Lương** trong Chấm công (`knowledge/nhan-su-luong.md`), lương đã trả cộng vào Chi phí. Cấp quyền cho quản lý vườn thì tick "Chấm công: người làm tháng", đừng tick "lương". **Chờ Hy xem.**
- Đã **bỏ phần lô** khỏi mọi màn hình, chỉ còn đồi (Hy yêu cầu 28/12/2026). Database vẫn giữ một lô ngầm cho mỗi đồi, xem `knowledge/doi-va-lo.md`.
- Vừa nối **Chấm công với Đồi canh tác**: thẻ mỗi đồi hiện hôm nay ai làm gì, người cuối xong việc thì tự ghi nhật ký và trừ kho, nhân sự ghi thêm đồi và việc. Luồng ở mục 5 của `knowledge/logic.md`. **Chờ Hy xem.**
- Đã đối chiếu code với `knowledge/logic.md`: Kho, Nhật ký canh tác và phần "ở đồi nào" của Nhân sự nay cũng ghi `audit_logs` (`stock_movements`, `farm_logs`, `staff_day_works`). Đã chạy thử cả luồng trên app thật với số liệu mẫu.
- Mọi luật Hy đã chốt gom ở `knowledge/logic.md`. Chưa rõ thì hỏi Hy, không tự ý làm.
- Hy muốn làm xong các màn hình trước, phân quyền chi tiết để sau.

## Đã xong

- AI workflow chuyển sang Angular 22 + Rust (Axum + SQLx) + PostgreSQL: rule, skill, script tạo module FE/BE.
- Ghi kế hoạch sản phẩm vào `knowledge/ke-hoach-san-pham.md`, xóa skill `zalo-mini-app`.
- Khung `frontend/`: 7 mảng, chia theo module, URL trùng đường dẫn folder `app-core/<mang>/<module>/<man-hinh>/`, menu điện thoại và máy tính, PWA, proxy sang BE. Build, unit test, Playwright (desktop + mobile) pass.
- Khung `backend/` + PostgreSQL 18 trong Docker (cổng 5433), API `/api/health`, khối "Kết nối máy chủ" ở màn Cài đặt. `sqlx-cli` đã cài.
- Đăng nhập SĐT, đổi/đặt lại mật khẩu, module `settings/users`, `settings/permission-groups`, `x-screen-code`, nhật ký `audit_logs`. Xem `knowledge/dang-nhap-phan-quyen.md`.
- `farm/plots`, `labor/attendance`, `labor/work-orders`, cả FE lẫn BE. Xem `knowledge/doi-va-lo.md`, `knowledge/danh-sach-ngay.md`, `knowledge/viec-khoan.md`.
- Bỏ đăng nhập Google/Facebook theo ý Hy.
- Sửa lỗi form không gửi lại được sau khi mất sóng, xem `debug/`.
- Sửa lỗi `cargo run` không build được khi database trống (`backend/.cargo/config.toml`), xem `debug/`. Từ nay sửa câu SQL phải chạy `cargo sqlx prepare -- --all-targets` rồi mới build.

## Việc tiếp theo

1. Sửa theo góp ý của Hy về giao diện mới và Chấm công.
2. Có khóa Gemini thì thử Nói AI thật: nói, chụp hóa đơn, chụp nhãn thuốc.
3. Hỏi Hy có dùng luôn Gemini cho ảnh sâu bệnh không.
4. Đi tiếp theo mục 7 của kế hoạch.

## Vướng mắc / cần user quyết

- Xem mục 9 của `knowledge/ke-hoach-san-pham.md`.
- Cấp quyền cho tổ trưởng thì chỉ tick "Chấm công: thợ khoán". Tick "Tiền công" là thấy tiền và trả tiền được.
- Hỏi Hy cho xóa 2 cột cũ không dùng nữa trong `work_orders`: `leader_id`, `worker_count`.
- Hy cần nhập tên thật và diện tích của 5 đồi.
- Cần Hy cho ngưỡng gió, mưa để làm gợi ý phun, tưới.
- Sơ đồ `archify/ai-workflow` vẽ từ trước khi có rule/skill BE, chưa vẽ lại.

## Git

Repo: https://github.com/GiaBao3009/erp-farm (công khai, nên không ghi mật khẩu, số điện thoại thật, số tiền thật vào code hay tài liệu). Nhánh chính là `main`.

## Lệnh hữu ích

```powershell
# Bật database (Docker Desktop phải đang chạy)
docker compose up -d --wait

# Chạy BE: http://127.0.0.1:8080/api/health (máy mới thì copy .env.example thành .env)
cd backend; cargo run

# Chạy FE, mở terminal khác: http://localhost:4200
cd frontend; npm install; npm start

# Kiểm tra FE
npm run build; npx ng test --watch=false; npm run e2e

# Kiểm tra BE: các lệnh ở mục 7 của .agents/rules/be-module-structure.md

# Tạo lại junction nếu clone repo ở máy mới (chạy ở gốc repo)
cmd /c mklink /J .claude\skills .agents\skills
cmd /c mklink /J .codex\skills .agents\skills
```
