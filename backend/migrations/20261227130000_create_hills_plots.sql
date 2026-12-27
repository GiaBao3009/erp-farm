CREATE TABLE hills (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    name       TEXT NOT NULL,
    -- Để trống khi chưa đo
    area_ha    NUMERIC(18, 3),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_hills_name UNIQUE (name),
    CONSTRAINT chk_hills_area_ha CHECK (area_ha > 0)
);

-- is_active = FALSE: lô đã ẩn, không chọn được khi ghi việc mới nhưng giữ dữ liệu cũ
CREATE TABLE plots (
    id            UUID PRIMARY KEY DEFAULT uuidv7(),
    hill_id       UUID NOT NULL REFERENCES hills (id),
    name          TEXT NOT NULL,
    area_ha       NUMERIC(18, 3),
    tree_count    INTEGER,
    planting_year INTEGER,
    is_active     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_plots_hill_id_name UNIQUE (hill_id, name),
    CONSTRAINT chk_plots_area_ha CHECK (area_ha > 0),
    CONSTRAINT chk_plots_tree_count CHECK (tree_count >= 0),
    CONSTRAINT chk_plots_planting_year CHECK (planting_year BETWEEN 1900 AND 2200)
);

-- Kế hoạch: bắt đầu với 5 đồi, mỗi đồi một lô. Tên tạm, đổi được trên màn hình Vườn
INSERT INTO hills (name) SELECT 'Đồi ' || n FROM generate_series(1, 5) AS n;
INSERT INTO plots (hill_id, name) SELECT id, 'Lô 1' FROM hills;
