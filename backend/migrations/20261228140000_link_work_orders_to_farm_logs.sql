-- Loại việc của việc khoán, cùng danh sách với nhật ký canh tác. Việc cũ chưa có loại nên là việc khác
ALTER TABLE work_orders ADD COLUMN task_kind TEXT NOT NULL DEFAULT 'other';
ALTER TABLE work_orders ALTER COLUMN task_kind DROP DEFAULT;
ALTER TABLE work_orders ADD CONSTRAINT chk_work_orders_task_kind CHECK (task_kind IN (
    'fertilizing', 'spraying', 'watering', 'pruning', 'mowing', 'flower_treatment', 'other'
));

-- Dòng nhật ký tự ghi khi mọi người cùng làm việc này đã xong. Nhật ký đã hủy thì coi như chưa ghi
ALTER TABLE work_orders ADD COLUMN farm_log_id UUID REFERENCES farm_logs (id);
CREATE INDEX idx_work_orders_farm_log_id ON work_orders (farm_log_id);
