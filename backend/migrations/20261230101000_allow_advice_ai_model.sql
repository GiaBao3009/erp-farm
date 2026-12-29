-- Hỏi AI trong Cẩm nang chọn được model riêng. advice: tư vấn việc nên làm
ALTER TABLE ai_models DROP CONSTRAINT chk_ai_models_task;
ALTER TABLE ai_models ADD CONSTRAINT chk_ai_models_task
    CHECK (task IN ('voice', 'bill', 'label', 'advice'));
