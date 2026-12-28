-- Sổ cây của từng đồi: mỗi lần cây chết hoặc trồng dặm ghi một dòng.
-- plots.tree_count luôn là số cây đang sống, máy chủ cộng trừ cùng lúc với dòng này
CREATE TABLE tree_changes (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id UUID NOT NULL,
    plot_id    UUID NOT NULL REFERENCES plots (id),
    kind       TEXT NOT NULL,
    quantity   INTEGER NOT NULL,
    changed_on DATE NOT NULL,
    note       TEXT NOT NULL DEFAULT '',
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_tree_changes_request_id UNIQUE (request_id),
    CONSTRAINT chk_tree_changes_kind CHECK (kind IN ('dead', 'replanted')),
    CONSTRAINT chk_tree_changes_quantity CHECK (quantity > 0)
);
CREATE INDEX idx_tree_changes_plot_id ON tree_changes (plot_id, changed_on DESC, id DESC);
CREATE INDEX idx_tree_changes_created_by ON tree_changes (created_by);
