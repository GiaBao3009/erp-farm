# Chi phí, Nhân công, Tài chính

**Liên quan:** `frontend/src/app/app-core/finance/`, `backend/src/modules/finance/`, `frontend/src/app/app-core/capital/`, `backend/src/modules/capital/`, `backend/migrations/20261228120000_create_finance.sql`, `frontend/e2e/finance.spec.ts`, `backend/tests/finance.rs`
**Cập nhật:** 2026-12-30

## 1. Mục đích

Xem vườn tốn bao nhiêu theo ngày, tháng, năm; còn nợ thợ nào bao nhiêu; vốn góp, tiền vay, tiền lãi. Làm nhỏ, vườn khoảng 10 ha.

Công thức nằm ở [finance.md](finance.md), luồng ở mục 5 của [logic.md](logic.md), không chép lại ở đây.

## 2. Cấu trúc

| Thẻ | Mã quyền | FE | BE |
|---|---|---|---|
| Chi phí | `finance.expenses` | `finance/expenses/` | `finance/expenses/` |
| Tiền công | `labor.work-orders` | `labor/work-orders/`, xem [viec-khoan.md](viec-khoan.md) | `labor/work_orders/` |
| Nhân công, mở từ "Xem theo từng thợ" ở Tiền công | `finance.labor-costs` | `finance/labor-costs/` | `finance/labor_costs/` |
| Vật tư | `finance.supply-costs` | `finance/supply-costs/` | `finance/supply_costs/` |
| Tài chính: Tổng quan | `capital.ledger` | `capital/overview/` | `capital/ledger/` |
| Tài chính: Sổ ghi | `capital.ledger` | `capital/ledger/` | `capital/ledger/` |
| Tài chính: Nợ | `capital.payables` | `capital/payables/` | `capital/payables/` |

- Chi phí lấy tiền khoán qua `work_orders::service::paid_total`, lương qua `salaries::service::paid_total` (`null` khi người xem không có quyền Lương), tiền vật tư qua `stock::service::bought_total`.
- Nhân công không có bảng riêng, đọc qua `work_orders::service::labor_report`. BE trả tổng cả vườn và từng thợ; chip lọc trên màn hình chỉ dựa vào `isUnpaid`.
- So với kỳ trước: `Period::previous` tìm ngày, tháng hoặc năm liền trước. API trả `changePercent`, trống khi kỳ trước bằng 0.
- Phần dùng chung: `shared/period.ts`, `shared/period-picker/` (chọn ngày, tháng, năm), `shared/money-list/` (danh sách khoản tiền, xóa có hỏi lại).

- Vật tư không có bảng riêng, đọc qua `stock::service::supply_report`.
- Tài chính lấy tổng chi phí vườn qua `expenses::service::farm_total`, luôn gồm lương.
- Tiền từ đâu: cột `paid_from`, `payer` ở `expenses`, `capital_entries`, `stock_movements`, `staff_payments`, `work_order_payments`. FE dùng chung `shared/money-source/`.
- Còn phải trả gọi `ledger::service::create_in` hoặc `expenses::service::create_in` trong cùng transaction khi trả, nên khoản trả hiện ở đúng một chỗ.
- Sổ ghi: `GET /api/capital/ledger?from&to&direction&kind&page`, gộp năm bảng trong `repo::list_book`, cùng nguồn với view `money_moves`. Thêm nguồn tiền mới thì sửa cả hai. BE tính `dayTotal`.
- Kiểu và API dùng chung cho ba thẻ nằm ở `shared/capital/`.
- Thẻ Nợ mở bằng quyền `capital.payables`, nhưng khoản vay và quỹ thì BE kiểm thêm quyền `capital.ledger`.
- File Excel: `GET /api/capital/ledger/export?from&to`, viết bằng `rust_xlsxwriter` trong `report.rs`. FE lưu file bằng `shared/save-file.ts`.
- Nạp Excel: `POST /api/capital/ledger/import/preview` và `/import`, đọc bằng `calamine` trong `import.rs`. File gửi dạng base64, tối đa 5 MB. Tìm cột theo tên tiêu đề của trang "Sổ thu chi". Mã dòng là sha256 của nội dung, dùng luôn làm `request_id`, lưu ở `capital_import_rows`.
- Loại cũ `investment` đã đổi thành `asset_purchase` trong migration `20261229120000`, khoản nào là mua đất thì xóa rồi ghi lại.

## 3. Lưu ý cho người sau

- Nhóm quyền "Cổ đông góp vốn" được tạo sẵn khi chạy migration, chỉ có quyền Xem Tài chính, chưa có ai. Quản trị thêm người trong Cài đặt.
- Cổ đông thấy **mọi** khoản, không chỉ phần mình góp (Hy chốt).
- Người có quyền xem Chi phí thì thấy tổng tiền khoán và tiền vật tư, dù không có quyền vào Tiền khoán hay giá trong Kho.
- Tên người góp, người cho vay gom theo chữ, không phân biệt hoa thường. Viết hai kiểu là thành hai người, nên form gợi ý tên đã ghi.
- Khoản ghi sai thì sửa hoặc xóa. Bản cũ còn trong `audit_logs`.
- Tiền mua vật tư làm tròn từng phiếu tới 1 đồng.
- Trả gốc có chọn khoản vay thì app chặn trả quá. Không chọn khoản thì không chặn, "Nợ gốc còn lại" có thể ra số âm.
- `supplies.unpricedCount` và `unpricedCount` của thợ là để báo số đang thiếu, không được bỏ.
- Ống béc, dụng cụ mua qua Kho thì đừng ghi thêm ở Chi phí khác, nếu không bị tính hai lần.
