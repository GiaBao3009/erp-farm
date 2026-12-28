-- Việc làm cho tất cả các đồi: plot_id trống nghĩa là mọi đồi đang canh tác
ALTER TABLE work_orders ALTER COLUMN plot_id DROP NOT NULL;
ALTER TABLE farm_logs ALTER COLUMN plot_id DROP NOT NULL;
ALTER TABLE staff_day_works ALTER COLUMN plot_id DROP NOT NULL;

-- Một ngày chỉ có một dòng "tất cả các đồi" cho mỗi loại việc, giống khi chọn từng đồi
ALTER TABLE staff_day_works DROP CONSTRAINT uq_staff_day_works;
ALTER TABLE staff_day_works ADD CONSTRAINT uq_staff_day_works
    UNIQUE NULLS NOT DISTINCT (staff_day_id, plot_id, task_kind);
