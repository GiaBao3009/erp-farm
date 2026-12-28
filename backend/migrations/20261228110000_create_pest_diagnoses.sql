-- Ảnh chụp chỗ nghi bị sâu bệnh. Kết quả nhận diện thêm sau, khi Hy chốt dịch vụ AI
CREATE TABLE pest_diagnoses (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Mã do máy người dùng tạo, gửi trùng (mất sóng rồi gửi lại) thì không ghi thêm
    request_id UUID NOT NULL,
    -- Trống là chưa ghi chụp ở lô nào
    plot_id    UUID REFERENCES plots (id),
    note       TEXT NOT NULL DEFAULT '',
    -- JPEG đã thu nhỏ trên máy người dùng. Ảnh nhỏ để hiện trong danh sách
    photo      BYTEA NOT NULL,
    thumbnail  BYTEA NOT NULL,
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_pest_diagnoses_request_id UNIQUE (request_id),
    CONSTRAINT chk_pest_diagnoses_photo CHECK (octet_length(photo) BETWEEN 1 AND 1500000),
    CONSTRAINT chk_pest_diagnoses_thumbnail CHECK (octet_length(thumbnail) BETWEEN 1 AND 60000)
);
CREATE INDEX idx_pest_diagnoses_plot_id ON pest_diagnoses (plot_id);
CREATE INDEX idx_pest_diagnoses_created_by ON pest_diagnoses (created_by);
CREATE INDEX idx_pest_diagnoses_created_at ON pest_diagnoses (created_at DESC, id DESC);
