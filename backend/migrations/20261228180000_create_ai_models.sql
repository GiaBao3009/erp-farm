-- Model AI cho từng loại việc. Chưa có dòng thì dùng model mặc định trong code
CREATE TABLE ai_models (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- voice: nghe nói. bill: đọc hóa đơn. label: đọc nhãn thuốc
    task       TEXT NOT NULL,
    -- Tên model của Gemini
    model      TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_ai_models_task UNIQUE (task),
    CONSTRAINT chk_ai_models_task CHECK (task IN ('voice', 'bill', 'label'))
);
