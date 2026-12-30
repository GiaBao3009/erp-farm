-- Kết quả sau khi xử lý bệnh đã rõ. Khỏi hoặc có đỡ thì hiện ở Thư viện, mục "Vườn mình đã làm"
-- (Hy duyệt 30/12/2026).
ALTER TABLE pest_diagnoses
    -- Trống là chưa ghi kết quả
    ADD COLUMN outcome       TEXT,
    -- Những việc đã làm, chọn từ tài liệu hoặc danh sách chung
    ADD COLUMN treatments    TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN outcome_note  TEXT NOT NULL DEFAULT '',
    -- Nhóm thuốc đã dùng: 'none' là không dùng thuốc, 'other' là nhóm khác, còn lại là mã IRAC, FRAC
    ADD COLUMN medicine_group TEXT NOT NULL DEFAULT 'none',
    ADD COLUMN outcome_by    UUID REFERENCES users (id),
    ADD COLUMN outcome_at    TIMESTAMPTZ,
    ADD CONSTRAINT chk_pest_diagnoses_outcome
        CHECK (outcome IN ('cured', 'better', 'not_better')),
    ADD CONSTRAINT chk_pest_diagnoses_outcome_disease CHECK (outcome IS NULL OR disease <> ''),
    ADD CONSTRAINT chk_pest_diagnoses_outcome_by
        CHECK (num_nulls(outcome, outcome_by, outcome_at) IN (0, 3)),
    ADD CONSTRAINT chk_pest_diagnoses_outcome_note CHECK (char_length(outcome_note) <= 300),
    ADD CONSTRAINT chk_pest_diagnoses_medicine_group CHECK (char_length(medicine_group) <= 30);
CREATE INDEX idx_pest_diagnoses_outcome_by ON pest_diagnoses (outcome_by);
