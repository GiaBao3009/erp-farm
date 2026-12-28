-- Sổ sự cố trong vườn: máy hỏng, ống vỡ, cây đổ... Xử lý xong thì đánh dấu, không xóa
CREATE TABLE incidents (
    id              UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id      UUID NOT NULL,
    description     TEXT NOT NULL,
    -- Trống là chung cả vườn
    plot_id         UUID REFERENCES plots (id),
    -- JPEG đã thu nhỏ trên máy người dùng. Không bắt buộc có ảnh
    photo           BYTEA,
    thumbnail       BYTEA,
    created_by      UUID NOT NULL REFERENCES users (id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    resolved_by     UUID REFERENCES users (id),
    resolved_at     TIMESTAMPTZ,
    -- Đã sửa thế nào
    resolution_note TEXT NOT NULL DEFAULT '',
    CONSTRAINT uq_incidents_request_id UNIQUE (request_id),
    CONSTRAINT chk_incidents_description CHECK (description <> ''),
    CONSTRAINT chk_incidents_photo CHECK (
        (photo IS NULL) = (thumbnail IS NULL)
        AND octet_length(photo) BETWEEN 1 AND 1500000
        AND octet_length(thumbnail) BETWEEN 1 AND 60000
    ),
    CONSTRAINT chk_incidents_resolved CHECK ((resolved_by IS NULL) = (resolved_at IS NULL))
);
CREATE INDEX idx_incidents_plot_id ON incidents (plot_id);
CREATE INDEX idx_incidents_created_by ON incidents (created_by);
CREATE INDEX idx_incidents_resolved_by ON incidents (resolved_by);
CREATE INDEX idx_incidents_created_at ON incidents (created_at DESC, id DESC);
