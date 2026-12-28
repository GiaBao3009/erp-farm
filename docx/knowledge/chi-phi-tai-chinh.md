# Chi phí, Nhân công, Tài chính

**Liên quan:** `frontend/src/app/app-core/finance/`, `backend/src/modules/finance/`, `backend/migrations/20261228120000_create_finance.sql`, `frontend/e2e/finance.spec.ts`, `backend/tests/finance.rs`
**Cập nhật:** 2026-12-28

## 1. Mục đích

Xem vườn tốn bao nhiêu theo ngày, tháng, năm; còn nợ thợ nào bao nhiêu; vốn góp, tiền vay, tiền lãi. Làm nhỏ, vườn khoảng 10 ha.

Công thức Hy chốt nằm ở mục 5 của [logic.md](logic.md), không chép lại ở đây.

## 2. Cấu trúc

| Thẻ | Mã quyền | FE | BE |
|---|---|---|---|
| Chi phí | `finance.expenses` | `finance/expenses/` | `finance/expenses/` |
| Nhân công | `finance.labor-costs` | `finance/labor-costs/` | `finance/labor_costs/` |
| Tài chính | `finance.capital` | `finance/capital/` | `finance/capital/` |

- Chi phí lấy tiền khoán qua `work_orders::service::paid_total`, lương qua `salaries::service::paid_total` (`null` khi người xem không có quyền Lương), tiền vật tư qua `stock::service::bought_total`.
- Nhân công không có bảng riêng, đọc qua `work_orders::service::labor_report`. BE trả tổng cả vườn và từng thợ; chip lọc trên màn hình chỉ dựa vào `isUnpaid`.
- So với kỳ trước: `Period::previous` tìm ngày, tháng hoặc năm liền trước. API trả `changePercent`, trống khi kỳ trước bằng 0.
- Phần dùng chung: `shared/period.ts`, `shared/period-picker/` (chọn ngày, tháng, năm), `shared/money-list/` (danh sách khoản tiền, xóa có hỏi lại).

## 3. Lưu ý cho người sau

- Nhóm quyền "Cổ đông góp vốn" được tạo sẵn khi chạy migration, chỉ có quyền Xem Tài chính, chưa có ai. Quản trị thêm người trong Cài đặt.
- Cổ đông thấy **mọi** khoản, không chỉ phần mình góp (Hy chốt).
- Người có quyền xem Chi phí thì thấy tổng tiền khoán và tiền vật tư, dù không có quyền vào Tiền khoán hay giá trong Kho.
- Khoản ghi sai thì xóa rồi ghi lại, không có sửa. Bản đã xóa còn trong `audit_logs`.
- Tiền mua vật tư làm tròn từng phiếu tới 1 đồng.
- Trả gốc nhiều hơn vay thì "Nợ gốc còn lại" ra số âm, app không chặn.
- `supplies.unpricedCount` và `unpricedCount` của thợ là để báo số đang thiếu, không được bỏ.
- Ống béc, dụng cụ mua qua Kho thì đừng ghi thêm ở Chi phí khác, nếu không bị tính hai lần.
