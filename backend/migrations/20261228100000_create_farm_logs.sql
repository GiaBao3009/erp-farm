-- Nhật ký canh tác: đã làm gì, ở lô nào, ngày nào. Ghi sai thì hủy, không xóa
CREATE TABLE farm_logs (
    id              UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id      UUID NOT NULL,
    -- Loại việc: bón phân, phun thuốc, tưới, cắt tỉa, cắt cỏ, xử lý ra hoa, việc khác
    -- (đúng thứ tự trong ràng buộc bên dưới)
    kind            TEXT NOT NULL,
    plot_id         UUID NOT NULL REFERENCES plots (id),
    done_on         DATE NOT NULL,
    -- Số ngày cách ly sau khi dùng thuốc, người dùng ghi theo nhãn thuốc. Trống là không theo dõi
    quarantine_days INTEGER,
    note            TEXT NOT NULL DEFAULT '',
    created_by      UUID NOT NULL REFERENCES users (id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    cancelled_by    UUID REFERENCES users (id),
    cancelled_at    TIMESTAMPTZ,
    CONSTRAINT uq_farm_logs_request_id UNIQUE (request_id),
    CONSTRAINT chk_farm_logs_kind CHECK (kind IN (
        'fertilizing', 'spraying', 'watering', 'pruning', 'mowing', 'flower_treatment', 'other'
    )),
    CONSTRAINT chk_farm_logs_quarantine_days CHECK (
        quarantine_days IS NULL
        OR (quarantine_days BETWEEN 1 AND 365 AND kind IN ('spraying', 'flower_treatment'))
    ),
    CONSTRAINT chk_farm_logs_cancelled CHECK ((cancelled_by IS NULL) = (cancelled_at IS NULL))
);
CREATE INDEX idx_farm_logs_plot_id ON farm_logs (plot_id);
CREATE INDEX idx_farm_logs_created_by ON farm_logs (created_by);
CREATE INDEX idx_farm_logs_cancelled_by ON farm_logs (cancelled_by);
CREATE INDEX idx_farm_logs_done_on ON farm_logs (done_on DESC, id DESC);

-- Phiếu xuất do nhật ký tự tạo. Muốn hủy thì hủy ở nhật ký
ALTER TABLE stock_movements ADD COLUMN farm_log_id UUID REFERENCES farm_logs (id);
ALTER TABLE stock_movements ADD CONSTRAINT chk_stock_movements_farm_log
    CHECK (farm_log_id IS NULL OR kind = 'issue');
CREATE INDEX idx_stock_movements_farm_log_id ON stock_movements (farm_log_id);

-- Số ngày cách ly ghi trên nhãn thuốc, tự điền khi ghi nhật ký phun
ALTER TABLE supplies ADD COLUMN quarantine_days INTEGER;
ALTER TABLE supplies ADD CONSTRAINT chk_supplies_quarantine_days CHECK (
    quarantine_days IS NULL OR (quarantine_days BETWEEN 1 AND 365 AND category = 'pesticide')
);
