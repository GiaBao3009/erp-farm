-- Chi phí khác: những khoản không nằm trong Kho và Chấm công (ống béc, dụng cụ lặt vặt...)
CREATE TABLE expenses (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id UUID NOT NULL,
    spent_on   DATE NOT NULL,
    amount     NUMERIC(18, 2) NOT NULL,
    -- Mua cái gì
    note       TEXT NOT NULL,
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_expenses_request_id UNIQUE (request_id),
    CONSTRAINT chk_expenses_amount CHECK (amount > 0),
    CONSTRAINT chk_expenses_note CHECK (note <> '')
);
CREATE INDEX idx_expenses_spent_on ON expenses (spent_on DESC, id DESC);
CREATE INDEX idx_expenses_created_by ON expenses (created_by);

-- Sổ thu chi vốn. Lãi vay do người dùng tự nhập mỗi lần trả, app không tính
CREATE TABLE capital_entries (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    request_id UUID NOT NULL,
    -- contribution: góp vốn. loan: vay. loan_repayment: trả gốc. loan_interest: trả lãi vay.
    -- investment: chi đầu tư. deposit: gửi tiết kiệm. deposit_withdrawal: rút tiết kiệm.
    -- deposit_interest: lãi tiền gửi. advance: tạm ứng. advance_return: hoàn tạm ứng
    kind       TEXT NOT NULL,
    entered_on DATE NOT NULL,
    amount     NUMERIC(18, 2) NOT NULL,
    -- Tên người hoặc ngân hàng
    party      TEXT NOT NULL,
    note       TEXT NOT NULL DEFAULT '',
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_capital_entries_request_id UNIQUE (request_id),
    CONSTRAINT chk_capital_entries_amount CHECK (amount > 0),
    CONSTRAINT chk_capital_entries_kind CHECK (kind IN (
        'contribution', 'loan', 'loan_repayment', 'loan_interest', 'investment', 'deposit',
        'deposit_withdrawal', 'deposit_interest', 'advance', 'advance_return'
    ))
);
CREATE INDEX idx_capital_entries_entered_on ON capital_entries (entered_on DESC, id DESC);
CREATE INDEX idx_capital_entries_created_by ON capital_entries (created_by);

-- Cộng tiền công đã trả theo ngày trả
CREATE INDEX idx_work_orders_paid_at ON work_orders (paid_at) WHERE paid_at IS NOT NULL;

-- Hy chốt 28/12/2026: cổ đông góp vốn xem được hết trang Tài chính, không sửa. Hy tự thêm người vào
INSERT INTO permission_groups (name) VALUES ('Cổ đông góp vốn') ON CONFLICT (name) DO NOTHING;
INSERT INTO permission_group_screens
    (group_id, screen_code, can_view, can_create, can_update, can_delete)
SELECT id, 'finance.capital', TRUE, FALSE, FALSE, FALSE
FROM permission_groups WHERE name = 'Cổ đông góp vốn'
ON CONFLICT DO NOTHING;

-- Chi phí ghi sai thì xóa rồi ghi lại, không còn quyền Sửa
UPDATE permission_group_screens SET can_update = FALSE WHERE screen_code = 'finance.expenses';
