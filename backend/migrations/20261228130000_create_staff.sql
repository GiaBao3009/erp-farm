-- Người làm thường xuyên của vườn (quản lý vườn, kỹ thuật), khác với thợ khoán trong bảng workers.
-- Bảng này không có tiền: người chấm công không được thấy lương
CREATE TABLE staff (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    name       TEXT NOT NULL,
    position   TEXT NOT NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_staff_name UNIQUE (name),
    CONSTRAINT chk_staff_name CHECK (name <> ''),
    CONSTRAINT chk_staff_position CHECK (position <> '')
);

-- Mỗi người mỗi ngày một dòng. Ngày chưa chấm thì không có dòng
CREATE TABLE staff_days (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    staff_id   UUID NOT NULL REFERENCES staff (id),
    work_date  DATE NOT NULL,
    -- full: cả ngày. half: nửa ngày. off: nghỉ
    status     TEXT NOT NULL,
    marked_by  UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_staff_days_staff_id_work_date UNIQUE (staff_id, work_date),
    CONSTRAINT chk_staff_days_status CHECK (status IN ('full', 'half', 'off'))
);
CREATE INDEX idx_staff_days_marked_by ON staff_days (marked_by);

-- Mức lương hiện tại. Tháng đã trả thì giữ mức cũ trong staff_payments
CREATE TABLE staff_pay_rates (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    staff_id   UUID NOT NULL REFERENCES staff (id),
    -- monthly: lương tháng, nghỉ không trừ. daily: lương một ngày công
    pay_method TEXT NOT NULL,
    pay_rate   NUMERIC(18, 2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_staff_pay_rates_staff_id UNIQUE (staff_id),
    CONSTRAINT chk_staff_pay_rates_pay_method CHECK (pay_method IN ('monthly', 'daily')),
    CONSTRAINT chk_staff_pay_rates_pay_rate CHECK (pay_rate > 0)
);

-- Lương đã trả, mỗi người mỗi tháng một lần. Có dòng ở đây thì tháng đó khóa chấm công
CREATE TABLE staff_payments (
    id          UUID PRIMARY KEY DEFAULT uuidv7(),
    staff_id    UUID NOT NULL REFERENCES staff (id),
    -- Ngày đầu của tháng được trả lương
    month       DATE NOT NULL,
    pay_method  TEXT NOT NULL,
    pay_rate    NUMERIC(18, 2) NOT NULL,
    worked_days NUMERIC(18, 3) NOT NULL,
    amount      NUMERIC(18, 2) NOT NULL,
    paid_on     DATE NOT NULL,
    paid_by     UUID NOT NULL REFERENCES users (id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_staff_payments_staff_id_month UNIQUE (staff_id, month),
    CONSTRAINT chk_staff_payments_month CHECK (EXTRACT(DAY FROM month) = 1),
    CONSTRAINT chk_staff_payments_pay_method CHECK (pay_method IN ('monthly', 'daily')),
    CONSTRAINT chk_staff_payments_amount CHECK (amount > 0)
);
CREATE INDEX idx_staff_payments_paid_on ON staff_payments (paid_on);
CREATE INDEX idx_staff_payments_paid_by ON staff_payments (paid_by);
