-- Ảnh kèm theo việc. Mọi người cùng làm một việc dùng chung một ảnh
CREATE TABLE task_photos (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- JPEG đã thu nhỏ trên máy người dùng. Ảnh nhỏ để hiện trong danh sách
    photo      BYTEA NOT NULL,
    thumbnail  BYTEA NOT NULL,
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_task_photos_photo CHECK (octet_length(photo) BETWEEN 1 AND 1500000),
    CONSTRAINT chk_task_photos_thumbnail CHECK (octet_length(thumbnail) BETWEEN 1 AND 60000)
);
CREATE INDEX idx_task_photos_created_by ON task_photos (created_by);
ALTER TABLE work_orders ADD COLUMN photo_id UUID REFERENCES task_photos (id);
CREATE INDEX idx_work_orders_photo_id ON work_orders (photo_id);

-- Vật tư dự kiến dùng cho cả việc, không phải cho từng người. Chưa trừ kho: bấm Xong việc thì
-- hỏi lại lượng rồi mới trừ. Mỗi người trong nhóm giữ một bản giống nhau
CREATE TABLE work_order_supplies (
    work_order_id UUID NOT NULL REFERENCES work_orders (id) ON DELETE CASCADE,
    supply_id     UUID NOT NULL REFERENCES supplies (id) ON DELETE CASCADE,
    quantity      NUMERIC(18, 3) NOT NULL,
    PRIMARY KEY (work_order_id, supply_id),
    CONSTRAINT chk_work_order_supplies_quantity CHECK (quantity > 0)
);
CREATE INDEX idx_work_order_supplies_supply_id ON work_order_supplies (supply_id);
