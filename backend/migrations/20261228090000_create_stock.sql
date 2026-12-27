-- Vật tư trong kho: phân bón, thuốc, nông cụ, đồ khác
CREATE TABLE supplies (
    id           UUID PRIMARY KEY DEFAULT uuidv7(),
    name         TEXT NOT NULL,
    category     TEXT NOT NULL,
    unit         TEXT NOT NULL,
    -- Người dùng tự đặt. Trống là không báo sắp hết
    min_quantity NUMERIC(18, 3),
    -- Số còn trong kho. Chỉ đổi trong cùng transaction với stock_movements
    quantity     NUMERIC(18, 3) NOT NULL DEFAULT 0,
    is_active    BOOLEAN NOT NULL DEFAULT TRUE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_supplies_category
        CHECK (category IN ('fertilizer', 'pesticide', 'tool', 'other')),
    CONSTRAINT chk_supplies_min_quantity CHECK (min_quantity > 0),
    CONSTRAINT chk_supplies_quantity CHECK (quantity >= 0)
);
CREATE UNIQUE INDEX uq_supplies_name ON supplies (lower(name));

-- Sổ kho: mỗi lần nhập, xuất là một dòng, không sửa, không xóa. Ghi sai thì thêm dòng đảo
CREATE TABLE stock_movements (
    id          UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id  UUID NOT NULL DEFAULT uuidv7(),
    supply_id   UUID NOT NULL REFERENCES supplies (id),
    -- receipt: nhập kho. issue: xuất dùng. reversal: đảo lại dòng reverses_id
    kind        TEXT NOT NULL,
    quantity    NUMERIC(18, 3) NOT NULL,
    -- Giá mua một đơn vị, chỉ có ở phiếu nhập. Trống là chưa ghi giá
    unit_price  NUMERIC(18, 2),
    moved_on    DATE NOT NULL,
    -- Xuất dùng cho lô nào. Trống là dùng chung cả vườn
    plot_id     UUID REFERENCES plots (id),
    note        TEXT NOT NULL DEFAULT '',
    reverses_id UUID REFERENCES stock_movements (id),
    created_by  UUID NOT NULL REFERENCES users (id),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_stock_movements_request_id UNIQUE (request_id),
    CONSTRAINT uq_stock_movements_reverses_id UNIQUE (reverses_id),
    CONSTRAINT chk_stock_movements_quantity CHECK (quantity > 0),
    CONSTRAINT chk_stock_movements_unit_price
        CHECK (unit_price IS NULL OR (unit_price > 0 AND kind = 'receipt')),
    CONSTRAINT chk_stock_movements_kind CHECK (
        (kind = 'receipt' AND reverses_id IS NULL AND plot_id IS NULL)
        OR (kind = 'issue' AND reverses_id IS NULL)
        OR (kind = 'reversal' AND reverses_id IS NOT NULL)
    )
);
CREATE INDEX idx_stock_movements_supply_id ON stock_movements (supply_id);
CREATE INDEX idx_stock_movements_plot_id ON stock_movements (plot_id);
CREATE INDEX idx_stock_movements_created_by ON stock_movements (created_by);
CREATE INDEX idx_stock_movements_moved_on ON stock_movements (moved_on DESC, id DESC);
