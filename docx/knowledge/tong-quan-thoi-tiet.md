# Tổng quan và thời tiết

**Liên quan:** `frontend/src/app/app-core/overview/dashboard/`, `frontend/src/app/app-core/weather/forecast/`, `frontend/src/app/shared/weather/`, `backend/src/modules/overview/dashboard/`, `backend/src/modules/weather/forecast/`, `frontend/e2e/overview-dashboard.spec.ts`, `backend/tests/overview_dashboard.rs`, `backend/tests/weather_forecast.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Mở app là thấy: đồi nào có việc trễ, hôm nay ai làm, việc nào sắp hết hạn, thời tiết tại vườn. Mọi con số lấy từ dữ liệu thật, không có số mẫu.

## 2. Cấu trúc file

| File | Vai trò |
|---|---|
| `dashboard/main/` | Màn hình. Giữ đồi đang chọn |
| `dashboard/dashboard.view.ts` | Gom việc, xét tình trạng của đồi |
| `dashboard/module/phone-summary/` | Phần đầu trang trên điện thoại: ngày, thời tiết, 3 con số, mỗi đồi một dòng, việc nên làm |
| `dashboard/module/top-menu/` | Cụm 3 nút góc trên và pop-up Thông báo, Lịch sử, Cài đặt |
| `dashboard/module/farm-map/` | Bản đồ. `farm-shapes.ts` là ranh 5 đồi |
| `dashboard/module/*` | Thẻ số, vòng tròn người, danh sách việc, vật tư sắp hết, tiền khoán |
| `shared/weather/` | Lấy và hiện thời tiết, dùng chung cho Tổng quan và Thời tiết |
| `shared/day-state.ts` | Tình trạng của một người trong ngày, dùng chung với Chấm công |
| BE `weather/forecast/client.rs` | Gọi MET Norway, giữ lại 30 phút |
| BE `weather/forecast/parse.rs` | Đọc dữ liệu MET Norway |

## 3. Luồng hoạt động

**Data flow:** `GET /api/overview/dashboard` trả đồi, danh sách ngày hôm nay, số việc khoán chờ xử lý, vật tư sắp hết (`lowSupplies`, chỉ hiện khối này khi có). `GET /api/weather/forecast` trả dự báo, hoặc `null` khi chưa có tọa độ.

**Pop-up góc trên** (Hy yêu cầu 28/12/2026): thông báo gom từ chính API Tổng quan (`openIncidents`, `quarantines`, `lowSupplies`, việc) bằng `listNotices`. Lịch sử chỉ tải khi mở, qua `GET /api/overview/dashboard/history`.

**UI flow:** bấm một đồi thì vòng tròn người và danh sách việc chỉ còn của đồi đó, bấm lại hoặc bấm "Xem cả vườn" để quay về. Dưới bản đồ hiện hai nút: "Đồi canh tác" mở `/farm/plots/get-list?hillId=...` chỉ xem đồi đó, "Giao việc" mở `/labor/attendance/process?hillId=...` chọn sẵn lô nếu đồi chỉ có một lô đang dùng. Đồi chưa canh tác không có nút Giao việc. Thẻ số luôn tính cả vườn.

**Cách đếm** (chỉ đếm, không có công thức tiền):

| Số | Cách đếm |
|---|---|
| Đồi đang trồng | Đồi có ít nhất 1 lô đang dùng. Đồi không có thì là "Chưa canh tác" |
| Người hôm nay | Số dòng trong Danh sách ngày, giống màn hình Chấm công |
| Việc | Những người cùng việc, cùng lô, cùng ngày là một việc. Chỉ tính việc chưa xong |
| Tình trạng đồi | Tình trạng gấp nhất: trễ hạn, hết hạn hôm nay, còn hạn, chưa có việc |
| Mưa 24 giờ tới, mưa cả ngày | Cộng lượng mưa dự báo của các mốc giờ |

**Quyền:** không có quyền Danh sách ngày thì BE không trả người và việc. Không có quyền Tiền khoán thì không trả số việc khoán. API này không bao giờ trả số tiền.

## 4. Lưu ý cho người sau

- Hy đã cho bỏ biểu đồ số người mỗi ngày, khối Nhật ký canh tác và nút Thêm người khỏi Tổng quan (28/12/2026), đừng thêm lại.
- Hy không cần âm lịch, tiết khí, và chọn nền sáng (28/12/2026).
- **Nút Chỉ đường** nằm đè góc trên bên phải bản đồ, mở Apple Maps bằng [Maps URL](https://developer.apple.com/documentation/mapkit/unified-map-urls), không cần khóa API. Hy chọn Apple thay Google ngày 28/12/2026 vì ảnh vệ tinh Google ở vườn chưa cập nhật. Tọa độ lấy từ `FARM_LATITUDE`, `FARM_LONGITUDE` qua API Tổng quan (`location`), trống thì ẩn nút. Ai có quyền xem Tổng quan đều thấy vị trí vườn.
- **Bật thời tiết:** điền `FARM_LATITUDE`, `FARM_LONGITUDE` trong `backend/.env` rồi chạy lại BE. Repo công khai nên không ghi tọa độ vào code hay tài liệu. Khi dùng thật thì điền thêm `WEATHER_CONTACT`, MET Norway yêu cầu có cách liên hệ.
- Bắt buộc ghi nguồn MET Norway (CC BY 4.0).
- **Nền bản đồ có hai kiểu** (Hy chốt 29/12/2026): Ảnh vệ tinh Esri hoặc Hình vẽ, chọn trong Cài đặt, mục Giao diện, hoặc nút Cài đặt góc trên Tổng quan. Nhớ riêng từng máy (`shared/map-style/`), mặc định là ảnh vệ tinh.
- App tự về hình vẽ khi: chưa có `ARCGIS_API_KEY`, chưa có tọa độ vườn, mất mạng, khóa sai hoặc hết hạn. Không dùng ảnh Apple Maps vì không được phép dùng lại.
- **Khóa ArcGIS:** điền vào `backend/.env`. Trình duyệt tải ảnh thẳng từ Esri nên khóa nằm trong trang của người đã đăng nhập: chỉ tạo khóa loại Public application, chỉ quyền Basemaps, và giới hạn Referrers theo địa chỉ app. Khóa sống tối đa 1 năm, hết hạn thì tạo khóa mới. Miễn phí 2 triệu ô ảnh mỗi tháng, mỗi lần mở bản đồ khoảng 24 ô.
- **Ranh đồi** lấy theo nét Hy khoanh trên ảnh Esri ngày 29/12/2026: Đồi 1 chỉ còn phần dưới cạnh nhà kho, Đồi 5 là khoảnh rừng phía trên Đồi 2. Ranh cũ (28/12) bỏ.
- **Canh ảnh với ranh đồi:** `farm-imagery.ts` xoay ảnh nửa vòng (hướng Bắc xuống dưới) và thu nhỏ, gốc là tọa độ vườn trong `.env`. Đổi tọa độ thì ảnh lệch theo, phải canh lại. Ảnh hiện tại chụp 21/01/2026, Esri cập nhật ảnh thì có thể lệch vài mét.
- **Độ nét:** mức 18 là mức gần nhất Esri có ở vùng này, mức 19 trở lên không có ảnh. App tăng nét bằng bộ lọc `#map-sharpen`. Muốn rõ hơn nữa thì cần ảnh flycam.
- Esri bắt buộc luôn hiện "Powered by Esri" và tên nguồn ảnh dưới bản đồ, không được bỏ.
- Đồi nối với bản đồ bằng `hills.map_number`, nên đổi tên đồi không sao. Thêm đồi mới thì phải vẽ ranh trong `farm-shapes.ts` và đặt `map_number`.
- Đồi 5 còn là đất rừng nên lô tạm của nó bị ẩn. Khi trồng thì bật lại "Đang canh tác" ở màn hình Đồi canh tác.
- Chưa có gợi ý nên phun, nên tưới: chờ Hy cho ngưỡng gió và mưa.
- Chưa có lịch việc theo lô. "Việc" ở đây lấy từ Danh sách ngày.
- `reqwest` dùng `ring`, không dùng `aws-lc-rs` vì thư viện đó cần cài thêm công cụ mới build được trên Windows.
