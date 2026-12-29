-- Hy chốt 29/12/2026: nạp sổ Excel hằng tháng vào Tài chính.
-- Mỗi dòng Excel đã nạp nhớ một mã, tính từ nội dung dòng đó (cũng là request_id của khoản đã ghi).
-- Nạp lại file thì bỏ qua dòng đã có, kể cả khi khoản đó đã sửa hoặc xóa trong app.
CREATE TABLE capital_import_rows (
    id         UUID PRIMARY KEY,
    created_by UUID NOT NULL REFERENCES users (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_capital_import_rows_created_by ON capital_import_rows (created_by);
