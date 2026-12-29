-- Hy chốt 29/12/2026: tách tiền mặt và ngân hàng, người góp trả hộ bằng tiền túi chỉ ghi một lần,
-- vật tư mua chịu, khoản còn phải trả, hạn vay, trả thợ nhiều đợt.
--
-- paid_from: cash tiền mặt, bank ngân hàng, member người góp vốn trả hộ (payer là tên người đó),
-- credit mua chịu (chỉ có ở phiếu nhập kho). Khoản ghi trước đây không rõ thì để ở ngân hàng.

-- Khoản còn phải trả: tiền đất, tài sản, vật tư mua chịu, việc khác
CREATE TABLE payables (
    id          UUID PRIMARY KEY DEFAULT uuidv7(),
    request_id  UUID NOT NULL,
    kind        TEXT NOT NULL,
    -- Trả cho ai
    party       TEXT NOT NULL,
    amount      NUMERIC(18, 2) NOT NULL,
    incurred_on DATE NOT NULL,
    -- Hẹn trả ngày nào. Trống là không hẹn
    due_on      DATE,
    note        TEXT NOT NULL DEFAULT '',
    -- Phiếu nhập kho mua chịu. Hủy phiếu thì khoản này mất theo
    movement_id UUID REFERENCES stock_movements (id),
    created_by  UUID NOT NULL REFERENCES users (id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_payables_request_id UNIQUE (request_id),
    CONSTRAINT uq_payables_movement_id UNIQUE (movement_id),
    CONSTRAINT chk_payables_amount CHECK (amount > 0),
    CONSTRAINT chk_payables_party CHECK (party <> ''),
    CONSTRAINT chk_payables_kind CHECK (kind IN ('land', 'asset', 'supply', 'other')),
    CONSTRAINT chk_payables_supply CHECK ((kind = 'supply') = (movement_id IS NOT NULL))
);
CREATE INDEX idx_payables_created_by ON payables (created_by);

-- Chi phí khác
ALTER TABLE expenses
    ADD COLUMN paid_from TEXT NOT NULL DEFAULT 'bank',
    ADD COLUMN payer TEXT NOT NULL DEFAULT '',
    ADD COLUMN payable_id UUID REFERENCES payables (id),
    ADD CONSTRAINT chk_expenses_paid_from CHECK (
        (paid_from IN ('cash', 'bank') AND payer = '') OR (paid_from = 'member' AND payer <> '')
    );
CREATE INDEX idx_expenses_payable_id ON expenses (payable_id);

-- Sổ thu chi vốn
ALTER TABLE capital_entries
    ADD COLUMN paid_from TEXT NOT NULL DEFAULT 'bank',
    ADD COLUMN payer TEXT NOT NULL DEFAULT '',
    ADD COLUMN payable_id UUID REFERENCES payables (id),
    -- Khoản vay mà lần trả gốc này trả vào. Trống là không rõ
    ADD COLUMN loan_id UUID REFERENCES capital_entries (id),
    -- Chỉ có ở khoản vay: ngày đáo hạn, lãi suất phần trăm một năm (để xem, app không tính lãi)
    ADD COLUMN due_on DATE,
    ADD COLUMN annual_rate NUMERIC(5, 2),
    ADD CONSTRAINT chk_capital_entries_paid_from CHECK (
        (paid_from IN ('cash', 'bank') AND payer = '') OR (paid_from = 'member' AND payer <> '')
    ),
    ADD CONSTRAINT chk_capital_entries_loan CHECK (
        (kind = 'loan' OR (due_on IS NULL AND annual_rate IS NULL))
        AND (kind = 'loan_repayment' OR loan_id IS NULL)
        AND annual_rate > 0
    );
CREATE INDEX idx_capital_entries_payable_id ON capital_entries (payable_id);
CREATE INDEX idx_capital_entries_loan_id ON capital_entries (loan_id);

-- supplier_payment: trả tiền vật tư mua chịu, đã nằm trong Chi phí từ lúc nhập kho.
-- cash_withdrawal: rút ngân hàng ra tiền mặt. cash_deposit: nộp tiền mặt vào ngân hàng
ALTER TABLE capital_entries DROP CONSTRAINT chk_capital_entries_kind;
ALTER TABLE capital_entries ADD CONSTRAINT chk_capital_entries_kind CHECK (kind IN (
    'contribution', 'loan', 'loan_repayment', 'loan_interest', 'land_purchase', 'asset_purchase',
    'deposit', 'deposit_withdrawal', 'deposit_interest', 'advance', 'advance_return',
    'member_advance', 'member_advance_return', 'other_income', 'supplier_payment',
    'cash_withdrawal', 'cash_deposit'
));

-- Phiếu nhập kho
ALTER TABLE stock_movements
    ADD COLUMN paid_from TEXT NOT NULL DEFAULT 'bank',
    ADD COLUMN payer TEXT NOT NULL DEFAULT '',
    ADD CONSTRAINT chk_stock_movements_paid_from CHECK (
        (paid_from = 'bank' AND payer = '')
        OR (kind = 'receipt' AND paid_from = 'cash' AND payer = '')
        OR (kind = 'receipt' AND paid_from = 'credit' AND payer = '' AND unit_price IS NOT NULL)
        OR (kind = 'receipt' AND paid_from = 'member' AND payer <> '')
    );

-- Lương nhân sự
ALTER TABLE staff_payments
    ADD COLUMN paid_from TEXT NOT NULL DEFAULT 'bank',
    ADD COLUMN payer TEXT NOT NULL DEFAULT '',
    ADD CONSTRAINT chk_staff_payments_paid_from CHECK (
        (paid_from IN ('cash', 'bank') AND payer = '') OR (paid_from = 'member' AND payer <> '')
    );

-- Từng lần trả thợ khoán, kể cả ứng trước. Thực trả của một việc = cộng các lần
CREATE TABLE work_order_payments (
    id            UUID PRIMARY KEY DEFAULT uuidv7(),
    request_id    UUID NOT NULL DEFAULT uuidv7(),
    work_order_id UUID NOT NULL REFERENCES work_orders (id),
    paid_on       DATE NOT NULL,
    amount        NUMERIC(18, 2) NOT NULL,
    note          TEXT NOT NULL DEFAULT '',
    paid_from     TEXT NOT NULL DEFAULT 'bank',
    payer         TEXT NOT NULL DEFAULT '',
    created_by    UUID NOT NULL REFERENCES users (id),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_work_order_payments_request_id UNIQUE (request_id),
    CONSTRAINT chk_work_order_payments_amount CHECK (amount > 0),
    CONSTRAINT chk_work_order_payments_paid_from CHECK (
        (paid_from IN ('cash', 'bank') AND payer = '') OR (paid_from = 'member' AND payer <> '')
    )
);
CREATE INDEX idx_work_order_payments_work_order_id ON work_order_payments (work_order_id);
CREATE INDEX idx_work_order_payments_paid_on ON work_order_payments (paid_on);
CREATE INDEX idx_work_order_payments_created_by ON work_order_payments (created_by);

-- Việc đã thanh toán trước đây thành một lần trả
INSERT INTO work_order_payments (work_order_id, paid_on, amount, created_by)
SELECT id, (paid_at AT TIME ZONE 'Asia/Ho_Chi_Minh')::date, amount - deduction, created_by
FROM work_orders
WHERE status = 'paid' AND amount > deduction;

-- Mọi lần tiền vào (số dương), tiền ra (số âm), để biết tiền mặt và ngân hàng còn bao nhiêu.
-- Phiếu nhập mua chịu không có ở đây vì chưa trả tiền
CREATE VIEW money_moves AS
SELECT entered_on AS moved_on, paid_from, payer,
       CASE WHEN kind IN ('contribution', 'loan', 'other_income', 'deposit_interest',
                          'deposit_withdrawal', 'advance_return', 'member_advance')
            THEN amount ELSE -amount END AS amount
FROM capital_entries WHERE kind NOT IN ('cash_withdrawal', 'cash_deposit')
UNION ALL
SELECT entered_on, 'cash', '', CASE WHEN kind = 'cash_withdrawal' THEN amount ELSE -amount END
FROM capital_entries WHERE kind IN ('cash_withdrawal', 'cash_deposit')
UNION ALL
SELECT entered_on, 'bank', '', CASE WHEN kind = 'cash_deposit' THEN amount ELSE -amount END
FROM capital_entries WHERE kind IN ('cash_withdrawal', 'cash_deposit')
UNION ALL
SELECT spent_on, paid_from, payer, -amount FROM expenses
UNION ALL
SELECT paid_on, paid_from, payer, -amount FROM work_order_payments
UNION ALL
SELECT paid_on, paid_from, payer, -amount FROM staff_payments
UNION ALL
SELECT m.moved_on, m.paid_from, m.payer, -ROUND(m.quantity * m.unit_price)
FROM stock_movements m
WHERE m.kind = 'receipt' AND m.paid_from <> 'credit' AND m.unit_price IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM stock_movements r WHERE r.reverses_id = m.id);

-- Chi phí khác giờ sửa được, giữ đúng quyền Thêm người dùng đang có
UPDATE permission_group_screens SET can_update = can_create
WHERE screen_code IN ('finance.expenses', 'capital.ledger');
-- Cổ đông xem được khoản còn phải trả như xem Tài chính
INSERT INTO permission_group_screens
    (group_id, screen_code, can_view, can_create, can_update, can_delete)
SELECT group_id, 'capital.payables', can_view, can_create, can_create, can_delete
FROM permission_group_screens WHERE screen_code = 'capital.ledger'
ON CONFLICT DO NOTHING;
