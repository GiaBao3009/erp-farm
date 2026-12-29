-- Hy chốt 29/12/2026: Chi đầu tư chia thành Mua đất và Tài sản khác.
-- Thêm tiền túi (người góp vốn trả hộ vườn, vườn trả lại hoặc trừ vào tiền góp) và thu khác
-- (bán cá...), vì sổ Excel cũ có và thiếu thì tiền còn trong quỹ không khớp.
ALTER TABLE capital_entries DROP CONSTRAINT chk_capital_entries_kind;

-- Khoản đầu tư cũ không biết thuộc loại nào thì để ở Tài sản khác, Hy xem lại
UPDATE capital_entries SET kind = 'asset_purchase' WHERE kind = 'investment';

ALTER TABLE capital_entries ADD CONSTRAINT chk_capital_entries_kind CHECK (kind IN (
    'contribution', 'loan', 'loan_repayment', 'loan_interest', 'land_purchase', 'asset_purchase',
    'deposit', 'deposit_withdrawal', 'deposit_interest', 'advance', 'advance_return',
    'member_advance', 'member_advance_return', 'other_income'
));
