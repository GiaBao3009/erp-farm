-- Gợi ý AI tự soạn mỗi sáng thứ Hai, mỗi tuần một dòng. Câu người dùng tự hỏi thì không lưu
CREATE TABLE guide_weekly_advices (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Ngày thứ Hai của tuần
    week_start DATE NOT NULL,
    -- Câu trả lời đã qua kiểm tra, đúng dạng gửi cho màn hình Cẩm nang
    answer     JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_guide_weekly_advices_week_start UNIQUE (week_start),
    CONSTRAINT chk_guide_weekly_advices_monday CHECK (EXTRACT(ISODOW FROM week_start) = 1)
);
