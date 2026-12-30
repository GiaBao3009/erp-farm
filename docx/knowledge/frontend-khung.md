# Khung FE

**Liên quan:** `frontend/src/app/app-core/`, `frontend/src/app/shared/`, `frontend/src/styles.scss`, `frontend/e2e/app-core.spec.ts`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Khung chung của app: menu, màu, font, PWA.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `app-core/app-core.*` | Khung: thanh điều hướng, chỗ hiện màn hình |
| `app-core/router.ts` | Danh sách menu |
| `shared/i18n/vi.ts` | Toàn bộ chữ tiếng Việt |
| `shared/icon/` | Biểu tượng SVG. Thêm biểu tượng thì thêm vào `ICON_PATHS` |
| `shared/icon/work-icons.ts` | Biểu tượng của từng loại việc, màu ở `.tile--<loại việc>` |
| `shared/photo/`, `shared/photo-picker/`, `shared/shrink-photo.ts` | Hiện ảnh nhỏ, chọn hoặc chụp ảnh, thu nhỏ ảnh |
| `shared/initial-pipe.ts` | Chữ cái trong ô cạnh tên người |
| `shared/empty-state/` | Khối báo chưa có dữ liệu |
| `shared/submission.ts` | Lưu form và giữ lỗi máy chủ, mọi form đều dùng |
| `shared/number-input.ts` | Đọc số tiền, khối lượng người dùng gõ |
| `shared/vnd-pipe.ts`, `shared/quantity-pipe.ts` | Hiện tiền, khối lượng |
| `shared/request-id.ts` | Mã chống ghi trùng khi gửi lại |
| `app-core/<mang>/<module>/<man-hinh>/` | `overview/dashboard/main`, `farm/plots/get-list`, `weather/forecast/main`, `warehouse/stock/get-list`, `labor/attendance/get-list`, `labor/work-orders/get-list`, `finance/expenses/get-list`, `settings/menu/main` |
| `src/styles.scss` | Biến màu, bóng, cỡ nút và các khối dùng chung. Component dùng `var(--color-...)`, không ghi mã màu |
| `proxy.conf.json` | Khi dev, chuyển `/api` và `/ws` sang BE ở cổng 8080 |
| `ngsw-config.json` | File được lưu sẵn để mở app khi mất mạng |

## 3. Luồng hoạt động

**UI flow:** mở app vào Tổng quan. Điện thoại có 3 nút ở dưới: Tổng quan, Nói AI, Chấm công; mục còn lại là hàng biểu tượng trên Tổng quan. Cài đặt mở từ viên thuốc góc trên của Tổng quan (`?panel=settings`), `/settings` cũ tự chuyển về đó. Người không xem được Tổng quan thì nút đầu là Thêm (`settings/more/main`). Máy tính có cột trái, Nói AI ở đáy cột.

## 4. Lưu ý cho người sau

- URL trùng đường dẫn folder: `/farm/plots/get-list` là `app-core/farm/plots/get-list/`. Vào `/farm` thì tự chuyển sang màn hình đầu tiên.
- Cách chia theo project `webapp-chips-erp` của Hy, nhưng viết bằng standalone component của Angular 22, không dùng `NgModule`.
- Service worker chỉ chạy ở bản build, không chạy với `npm start`. Nó chỉ giúp **mở được app** khi mất mạng, chưa lưu tạm dữ liệu nhập.
- Đổi biểu tượng app: sửa `public/icons/icon.svg` rồi xuất lại PNG 180, 192, 512.
- Test Playwright kiểm tra tràn ngang ở 7 bề rộng từ 360px tới 1920px, cỡ nút và trợ năng (axe). Axe không đo được chữ nằm trên hình vẽ bản đồ, nên nhãn trên bản đồ luôn có nền đặc.

## 5. Giao diện

Web trước, theo mẫu dashboard nông trại Hy gửi: nền xám nhạt, thẻ trắng viền mảnh, xanh lá đậm. Từ 28/12/2026 theo hướng Hy chọn: góc bo lớn, menu và bộ lọc kiểu viên thuốc, **chữ to nhỏ rõ ràng**, ô màu có biểu tượng, chữ ngắn, **nền sáng**. Tham khảo ảnh `docs/ui-ref` của app farm-diary, không chép. Ba mốc: dưới 48rem là điện thoại, từ 48rem là máy tính bảng, từ 64rem là máy tính.

| Khối trong `styles.scss` | Dùng cho | Khi màn hình nhỏ |
|---|---|---|
| `.card` | Thẻ trắng | Giữ nguyên |
| `.table`, `.table__head`, `.table__row` | Bảng nhiều cột (Danh sách ngày, Tiền khoán). Màn hình khai báo `--columns` | Bảng hẹp dưới 70rem thì mỗi dòng thành một thẻ |
| `.rows`, `.rows__head`, `.rows__item` | Bảng ít cột (Người dùng, Nhóm quyền) | Các ô xếp dưới tên |
| `.actions` | Hàng nút, dồn về bên phải, nút chính đứng cuối | Giữ nguyên |
| `.split`, `.form--wide` | Màn hình nhập liệu 2 cột | Còn 1 cột |
| `.segmented` | Thanh chuyển màn hình, chuyển cách xem | Giữ nguyên |
| `.button`, `.button--primary`, `.button--icon` | Nút. Mỗi khối chỉ 1 nút chính nền đậm | Cao 48px |
| `.tile`, `.tile--info`... | Ô màu chứa biểu tượng, mỗi loại nội dung một màu | Giữ nguyên |
| `.strip` | Một dòng việc, vạch màu bên trái là tình trạng | Giữ nguyên |
| `.chip`, `.chip--small` | Nút lọc viên thuốc | Tự xuống dòng |
| `.card-title` | Tên khối kèm ô biểu tượng | Giữ nguyên |
| `.avatar`, `.badge`, `.dot` | Chữ cái tên, nhãn, chấm tình trạng | Giữ nguyên |

- Cỡ chữ: `--text-hero` (con số chính của trang), `--text-number`, `--text-item`, `--text-note`. Đừng tự đặt cỡ khác.
- Màu của bản đồ nằm trong các biến `--color-map-...`.
- Màu tình trạng (`--color-waiting`, `--color-working`, `--color-left`, `--color-done`) đã kiểm tra cho người mù màu. Luôn đi kèm chữ.
