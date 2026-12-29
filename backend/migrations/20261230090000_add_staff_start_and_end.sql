-- Ngày vào làm và ngày nghỉ hẳn, để chia lương tháng theo số ngày (Hy chốt 30/12/2026).
-- started_on trống là làm từ trước khi có app. ended_on trống là còn làm, hoặc nghỉ trước khi có cột này.
ALTER TABLE staff
    ADD COLUMN started_on DATE,
    ADD COLUMN ended_on   DATE,
    ADD CONSTRAINT chk_staff_dates CHECK (ended_on >= started_on);
