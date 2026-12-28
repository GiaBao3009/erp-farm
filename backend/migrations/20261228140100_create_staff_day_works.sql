-- Trong ngày nhân sự ở lô nào, làm gì. Một ngày đi được nhiều lô. Không ảnh hưởng ngày công và lương
CREATE TABLE staff_day_works (
    id           UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Bỏ chấm ngày đó thì phần này cũng bỏ
    staff_day_id UUID NOT NULL REFERENCES staff_days (id) ON DELETE CASCADE,
    plot_id      UUID NOT NULL REFERENCES plots (id),
    -- Cùng danh sách loại việc với nhật ký canh tác
    task_kind    TEXT NOT NULL,
    note         TEXT NOT NULL DEFAULT '',
    created_by   UUID NOT NULL REFERENCES users (id),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_staff_day_works UNIQUE (staff_day_id, plot_id, task_kind),
    CONSTRAINT chk_staff_day_works_task_kind CHECK (task_kind IN (
        'fertilizing', 'spraying', 'watering', 'pruning', 'mowing', 'flower_treatment', 'other'
    ))
);
CREATE INDEX idx_staff_day_works_plot_id ON staff_day_works (plot_id);
CREATE INDEX idx_staff_day_works_created_by ON staff_day_works (created_by);
