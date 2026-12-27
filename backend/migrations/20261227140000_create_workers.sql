-- Thợ thuê, không đăng nhập. Chỉ lưu tên. Nghỉ hẳn thì ẩn, không xóa để giữ lịch sử
CREATE TABLE workers (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    name       TEXT NOT NULL,
    is_active  BOOLEAN NOT NULL DEFAULT TRUE,
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_workers_name CHECK (name <> '')
);
CREATE UNIQUE INDEX uq_workers_name ON workers (lower(name));
CREATE INDEX idx_workers_created_by ON workers (created_by);
