# Cách tính tiền trong app

**Liên quan:** `backend/src/modules/capital/`, `backend/src/modules/finance/`, `backend/src/shared/money_source.rs`, `backend/migrations/20261229130000_add_money_sources.sql`, `backend/tests/finance.rs`, `backend/tests/money.rs`
**Cập nhật:** 2026-12-30

> Mọi công thức tiền nằm ở đây. Luồng ghi ở đâu, đi tới đâu thì xem [logic.md](logic.md). Cấu trúc code và quyền thì xem [chi-phi-tai-chinh.md](chi-phi-tai-chinh.md).
> Đổi công thức thì hỏi Hy trước, rồi sửa file này cùng lúc với code. Ví dụ trong file là số bịa, không phải tiền của vườn.

## 1. Chi phí (theo ngày, tháng, năm)

**Tổng chi phí = tiền khoán đã trả + lương đã trả + vật tư mua về kho + chi phí khác**

| Phần | Tính số nào | Tính vào ngày nào |
|---|---|---|
| Tiền khoán | Cộng từng lần trả thợ, kể cả ứng trước | Ngày trả của từng lần |
| Lương | Lương đã trả | Ngày trả lương |
| Vật tư | Số lượng x giá mua của từng phiếu nhập, kể cả mua chịu, trừ phiếu đã hủy | Ngày nhập kho |
| Chi phí khác | Số tiền tự ghi | Ngày chi |

- Lương tháng của người vào hoặc nghỉ hẳn giữa tháng (Hy chốt 30/12/2026) = lương tháng / số ngày trong tháng x số ngày từ lúc vào tới lúc nghỉ, tính cả hai ngày đó, làm tròn tới đồng. Ngày nghỉ lẻ không trừ.
- Tăng, giảm % = (kỳ này - kỳ trước) / kỳ trước. Kỳ trước bằng 0 thì không hiện.
- **Không** nằm trong chi phí: lãi vay, trả gốc, mua đất, mua tài sản khác, tạm ứng.
- Phiếu nhập chưa ghi giá thì không cộng được, app báo có bao nhiêu phiếu.
- Tiền vật tư **đã dùng** theo đồi (nhập trước xuất trước) chỉ để xem, không cộng thêm. Xuất kho không ghi đồi, hoặc cho tất cả các đồi, thì vào "Dùng chung cả vườn".

## 2. Tiền khoán và nợ thợ

- Thành tiền: trọn gói là số nhập vào; theo số lượng, diện tích là khối lượng x đơn giá.
- **Còn phải trả của một việc = thành tiền - các lần đã trả.** Lúc Trả hết thì trừ thêm số trừ (người trả tự nhập kèm lý do).
- Thực trả = cộng mọi lần đã trả của việc đó.
- **Cần trả** ở thẻ Tiền công = tiền khoán cần trả + lương cần trả, **của mọi tháng**.
  - Tiền khoán cần trả: việc **đã xong**, có giá, lấy thành tiền trừ số đã đưa trước.
  - Lương cần trả: mọi tháng chưa trả của từng người. Tháng này tính tới hôm nay, nên lương ngày còn tăng.
  - Việc chưa có giá và người chưa đặt mức lương không cộng được, nằm ở "Chưa có giá".
  - Người không có quyền Lương thì tổng không gồm lương.

Báo cáo Nhân công theo tháng, mỗi thợ một dòng:

| Cột | Nghĩa |
|---|---|
| Việc xong, Tiền khoán | Việc có ngày **làm xong** trong tháng, và thành tiền của những việc đó |
| Đã trả trong tháng | Các lần trả có ngày trả trong tháng, kể cả ứng trước và trả cho việc tháng trước |
| Còn nợ | Cộng dồn tới hết tháng: việc đã xong mà chưa trả đủ, lấy thành tiền trừ số đã trả |
| Đã ứng | Cộng dồn tới hết tháng: tiền đã trả cho việc **chưa xong**. Không trừ vào Còn nợ |

Vì có trả trước, trả sau nên "Tiền khoán - Đã trả" không nhất thiết bằng "Còn nợ".

## 3. Quỹ của vườn

**Tiền còn trong quỹ = tiền vào - tiền ra - chi phí vườn đã trả tiền**, cộng từ trước tới nay.

| Tiền vào | Tiền ra |
|---|---|
| Góp vốn, Vay tiền, Thu khác, Lãi tiền gửi, Rút tiết kiệm, Hoàn tạm ứng, Ứng tiền túi | Mua đất, Mua tài sản khác, Trả lãi vay, Trả nợ gốc, Gửi tiết kiệm, Tạm ứng, Trả lại tiền túi, Trả tiền mua chịu |

- **Chi phí vườn đã trả tiền** = tổng chi phí (mục 1, luôn gồm lương) - vật tư mua chịu. Hàng mua chịu làm quỹ giảm vào ngày trả người bán, không phải ngày nhập kho.
- Rút ngân hàng ra tiền mặt và Nộp tiền mặt vào ngân hàng: quỹ không đổi.
- Từng tháng: cuối tháng còn = đầu tháng còn + tiền vào - tiền ra.

**Hai chỗ để tiền** (Hy chốt 29/12/2026): mỗi khoản ghi rõ tiền mặt hay ngân hàng.

**Quỹ = tiền mặt còn + ngân hàng còn.** Khoản ghi trước 29/12/2026 không rõ thì tính ở ngân hàng.

| Loại | Tiền mặt | Ngân hàng |
|---|---|---|
| Thu, chi bằng tiền mặt | + hoặc - | |
| Thu, chi qua ngân hàng | | + hoặc - |
| Rút ngân hàng ra tiền mặt | + | - |
| Nộp tiền mặt vào ngân hàng | - | + |
| Người góp trả hộ, mua chịu | không đổi | không đổi |

**Tổng từng ngày trong Sổ ghi = tiền vào - tiền ra của ngày đó.** Khoản có người trả hộ và khoản chuyển giữa tiền mặt, ngân hàng tính là 0 vì quỹ không đổi. Đang lọc thì chỉ cộng những dòng đúng bộ lọc. Cộng mọi ngày trong tháng phải bằng cuối tháng còn - đầu tháng còn, test `money.rs` kiểm tra điều này.

## 4. Người góp trả hộ bằng tiền túi

- Chỉ ghi **một lần** ở món đã mua, chọn "Người trả hộ" và ghi tên.
- App tự hiểu là hai việc cùng số tiền: vườn chi cho món đó, và người đó ứng tiền túi. Hai số bù nhau nên quỹ không đổi.
- **Vườn nợ một người = tiền người đó trả hộ + Ứng tiền túi - Trả lại tiền túi.** Tên gom theo chữ, không phân biệt hoa thường.
- Dùng được ở: Chi phí khác, Nhập kho, Tiền khoán, Lương, và ở Sổ ghi với Mua đất, Mua tài sản khác, Trả lãi vay, Trả nợ gốc, Trả tiền mua chịu.

## 5. Khoản vay

- Nợ gốc còn lại của cả vườn = Vay tiền - Trả nợ gốc.
- **Còn nợ của một khoản vay = số đã vay - các lần trả gốc chọn đúng khoản đó.** App chặn trả quá số còn nợ.
- Trả gốc ghi "Không rõ khoản nào" thì vẫn trừ vào nợ chung, nhưng không trừ vào khoản vay nào.
- Lãi vay **tự nhập** mỗi lần trả. Lãi suất chỉ để xem, app không tính lãi.
- Số ngày còn lại = ngày đáo hạn - hôm nay (giờ Việt Nam). Nhắc khi còn từ 30 ngày, nhắc gấp khi còn từ 7 ngày, quá hạn thì đỏ tới khi trả hết.

## 6. Khoản còn phải trả

**Còn nợ = số nợ ban đầu - các lần đã trả.** App chặn trả quá số còn nợ. Ghi khoản nợ thì **chưa** trừ quỹ, trả mới trừ.

| Nợ tiền gì | Bấm Trả thì ghi vào | Tính vào Chi phí | Trừ quỹ |
|---|---|---|---|
| Tiền đất | Sổ ghi, Mua đất | Không | Ngày trả |
| Tài sản khác | Sổ ghi, Mua tài sản khác | Không | Ngày trả |
| Vật tư mua chịu | Sổ ghi, Trả tiền mua chịu | Có, ngày **nhập kho** | Ngày trả |
| Việc khác | Chi phí khác | Có, ngày trả | Ngày trả |

Ví dụ (số bịa): nhập kho 10 bao phân giá 100.000 đ, mua chịu. Chi phí tăng 1.000.000 đ ngay, quỹ chưa đổi, Còn phải trả thêm 1.000.000 đ. Trả 400.000 đ thì quỹ giảm 400.000 đ, còn nợ 600.000 đ, Chi phí không đổi.

## 7. Các số còn lại ở Tài chính

- Còn gửi tiết kiệm = Gửi - Rút. Còn tạm ứng = Tạm ứng - Hoàn tạm ứng.
- Còn ứng tiền túi = Ứng tiền túi + tiền trả hộ - Trả lại tiền túi.
- Mọi số ở mục này cộng từ trước tới nay, không theo tháng.

## 8. Nạp Excel

- Số tiền trong Excel làm tròn tới 1 đồng rồi mới ghi, từ 0,5 đồng thì lên. Vì vậy tổng trong app có thể lệch file vài đồng.
- Dòng nạp vào tính y như khoản ghi tay: Chi phí vườn vào Chi phí (mục 1), loại khác vào Sổ ghi (mục 3). Không có công thức riêng.
- Không ghi "Tiền từ đâu" thì tính là ngân hàng. Có "Ai trả hộ" thì không trừ quỹ, vườn nợ người đó (mục 4).
- Chống tính hai lần: dòng đã nạp thì bỏ qua. Hai dòng giống hệt nhau trong cùng một file là hai khoản thật, vẫn tính đủ hai.

## 9. Luật chung

- Làm tròn tới 1 đồng, từ 0,5 đồng thì lên. Tiền vật tư làm tròn từng phiếu.
- Chỉ BE tính tiền, FE chỉ hiện.
- Kiểm tra nhanh khi nghi sai: tiền mặt + ngân hàng phải bằng Tiền còn trong quỹ. Hai số này tính theo hai đường khác nhau (view `money_moves` và tổng từng loại), test `money.rs` so hai đường.
