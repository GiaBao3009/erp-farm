-- Việc khoán: một việc, một lô, một tổ trưởng nhận cả khoản
CREATE TABLE work_orders (
    id             UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không tạo thêm việc
    request_id     UUID NOT NULL,
    task_name      TEXT NOT NULL,
    plot_id        UUID NOT NULL REFERENCES plots (id),
    leader_id      UUID NOT NULL REFERENCES users (id),
    worker_count   INTEGER NOT NULL,
    start_date     DATE NOT NULL,
    end_date       DATE NOT NULL,
    -- lump_sum: trọn gói, nhập thẳng thành tiền. quantity, area: khối lượng x đơn giá
    pricing_method TEXT NOT NULL,
    quantity       NUMERIC(18, 3),
    unit           TEXT,
    unit_price     NUMERIC(18, 2),
    amount         NUMERIC(18, 2) NOT NULL,
    -- in_progress: chưa xong. done: xong, chưa thanh toán. paid: đã thanh toán, khóa
    status         TEXT NOT NULL DEFAULT 'in_progress',
    done_at        TIMESTAMPTZ,
    paid_at        TIMESTAMPTZ,
    note           TEXT NOT NULL DEFAULT '',
    created_by     UUID NOT NULL REFERENCES users (id),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_work_orders_request_id UNIQUE (request_id),
    CONSTRAINT chk_work_orders_worker_count CHECK (worker_count > 0),
    CONSTRAINT chk_work_orders_dates CHECK (end_date >= start_date),
    CONSTRAINT chk_work_orders_amount CHECK (amount > 0),
    CONSTRAINT chk_work_orders_pricing CHECK (
        (pricing_method = 'lump_sum'
            AND quantity IS NULL AND unit IS NULL AND unit_price IS NULL)
        OR (pricing_method IN ('quantity', 'area')
            AND quantity > 0 AND unit IS NOT NULL AND unit_price > 0)
    ),
    CONSTRAINT chk_work_orders_status CHECK (
        (status = 'in_progress' AND done_at IS NULL AND paid_at IS NULL)
        OR (status = 'done' AND done_at IS NOT NULL AND paid_at IS NULL)
        OR (status = 'paid' AND done_at IS NOT NULL AND paid_at IS NOT NULL)
    )
);
CREATE INDEX idx_work_orders_plot_id ON work_orders (plot_id);
CREATE INDEX idx_work_orders_leader_id ON work_orders (leader_id);
CREATE INDEX idx_work_orders_created_by ON work_orders (created_by);
CREATE INDEX idx_work_orders_start_date ON work_orders (start_date DESC, id DESC);
