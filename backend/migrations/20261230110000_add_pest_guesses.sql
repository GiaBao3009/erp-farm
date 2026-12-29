-- AI đoán bệnh trên ảnh, người đi kiểm tra ngoài vườn ghi bệnh thật.
-- Ảnh đã rõ bệnh được gửi kèm lần hỏi sau để AI so với vườn mình (Hy chốt 30/12/2026).
ALTER TABLE pest_diagnoses
    -- Trống là chưa hỏi AI
    ADD COLUMN asked_at    TIMESTAMPTZ,
    -- Số ảnh đã rõ bệnh của vườn gửi kèm lúc hỏi
    ADD COLUMN sample_count INT NOT NULL DEFAULT 0,
    -- Bệnh thật. Trống là chưa biết
    ADD COLUMN disease     TEXT NOT NULL DEFAULT '',
    -- Đã đi xem mà vẫn chưa rõ
    ADD COLUMN is_unsure   BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN verified_by UUID REFERENCES users (id),
    ADD COLUMN verified_at TIMESTAMPTZ,
    ADD CONSTRAINT chk_pest_diagnoses_disease CHECK (char_length(disease) <= 60),
    ADD CONSTRAINT chk_pest_diagnoses_unsure CHECK (NOT is_unsure OR disease = '');
CREATE INDEX idx_pest_diagnoses_verified_by ON pest_diagnoses (verified_by);

-- Các bệnh AI nghi ngờ, thứ tự 1 là giống nhất
CREATE TABLE pest_guesses (
    diagnosis_id UUID NOT NULL REFERENCES pest_diagnoses (id) ON DELETE CASCADE,
    rank         INT  NOT NULL,
    disease      TEXT NOT NULL,
    -- Cách kiểm tra lại ngoài vườn. Không có tên thuốc, liều lượng
    check_text   TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (diagnosis_id, rank),
    CONSTRAINT chk_pest_guesses_rank CHECK (rank BETWEEN 1 AND 3)
);

-- Thêm loại việc cho Model AI: đoán bệnh
ALTER TABLE ai_models DROP CONSTRAINT chk_ai_models_task;
ALTER TABLE ai_models ADD CONSTRAINT chk_ai_models_task
    CHECK (task IN ('voice', 'bill', 'label', 'advice', 'pest'));
