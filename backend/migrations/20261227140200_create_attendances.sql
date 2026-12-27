-- Mỗi dòng là một lần vào làm rồi về của một việc. Trong ngày về rồi quay lại thì có nhiều dòng
CREATE TABLE attendances (
    -- Do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không tạo thêm dòng
    id             UUID PRIMARY KEY DEFAULT uuidv7(),
    work_order_id  UUID NOT NULL REFERENCES work_orders (id),
    -- Ngày theo giờ Việt Nam của check_in_at
    work_date      DATE NOT NULL,
    -- Giờ lúc bấm trên điện thoại. created_at là giờ máy chủ nhận được, để đối chiếu
    check_in_at    TIMESTAMPTZ NOT NULL,
    check_out_at   TIMESTAMPTZ,
    -- Người nhập hoặc sửa giờ bằng tay. Giờ cũ nằm trong audit_logs
    time_edited_by UUID REFERENCES users (id),
    created_by     UUID NOT NULL REFERENCES users (id),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_attendances_time CHECK (check_out_at >= check_in_at)
);
-- Đang làm mà chưa về thì không điểm danh vào thêm lần nữa
CREATE UNIQUE INDEX uq_attendances_open ON attendances (work_order_id, work_date)
    WHERE check_out_at IS NULL;
CREATE INDEX idx_attendances_work_date ON attendances (work_date, work_order_id);
CREATE INDEX idx_attendances_work_order_id ON attendances (work_order_id);
CREATE INDEX idx_attendances_time_edited_by ON attendances (time_edited_by);
CREATE INDEX idx_attendances_created_by ON attendances (created_by);
