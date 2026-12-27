-- Hy chốt 27/12/2026: mỗi việc khoán là của một thợ, có tiền riêng.
-- Tổ trưởng nhập người và việc trước, giám đốc điền tiền sau.
ALTER TABLE work_orders ADD COLUMN worker_id UUID REFERENCES workers (id);

-- Việc ghi theo kiểu cũ chỉ có tổ trưởng: lấy tên tổ trưởng làm tên thợ để không mất dữ liệu
INSERT INTO workers (name, created_by)
SELECT DISTINCT ON (lower(u.full_name)) u.full_name, u.id
FROM work_orders o
JOIN users u ON u.id = o.leader_id
ORDER BY lower(u.full_name), u.id;
UPDATE work_orders o
SET worker_id = w.id
FROM users u
JOIN workers w ON lower(w.name) = lower(u.full_name)
WHERE u.id = o.leader_id;

ALTER TABLE work_orders ALTER COLUMN worker_id SET NOT NULL;
CREATE INDEX idx_work_orders_worker_id ON work_orders (worker_id);

-- Hai cột của kiểu cũ, không dùng nữa
ALTER TABLE work_orders ALTER COLUMN leader_id DROP NOT NULL;
ALTER TABLE work_orders ALTER COLUMN worker_count SET DEFAULT 1;

-- Chưa có tiền thì 5 cột tiền đều trống, và chưa thanh toán được
ALTER TABLE work_orders ALTER COLUMN pricing_method DROP NOT NULL;
ALTER TABLE work_orders ALTER COLUMN amount DROP NOT NULL;
ALTER TABLE work_orders DROP CONSTRAINT chk_work_orders_pricing;
ALTER TABLE work_orders ADD CONSTRAINT chk_work_orders_pricing CHECK (
    CASE
        WHEN pricing_method IS NULL THEN
            num_nonnulls(quantity, unit, unit_price, amount) = 0 AND status <> 'paid'
        WHEN pricing_method = 'lump_sum' THEN
            num_nonnulls(quantity, unit, unit_price) = 0 AND amount IS NOT NULL
        WHEN pricing_method IN ('quantity', 'area') THEN
            num_nulls(quantity, unit, unit_price, amount) = 0 AND quantity > 0 AND unit_price > 0
        ELSE FALSE
    END
);

-- Số tiền trừ khi trả, người trả tự nhập. Thực trả = amount - deduction
ALTER TABLE work_orders ADD COLUMN deduction NUMERIC(18, 2) NOT NULL DEFAULT 0;
ALTER TABLE work_orders ADD COLUMN deduction_reason TEXT NOT NULL DEFAULT '';
ALTER TABLE work_orders ADD CONSTRAINT chk_work_orders_deduction CHECK (
    deduction = 0
    OR (deduction > 0 AND deduction <= amount AND deduction_reason <> '' AND status = 'paid')
);
