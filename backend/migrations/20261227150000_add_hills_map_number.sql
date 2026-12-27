-- Số thứ tự của đồi trên bản đồ Tổng quan (1 đến 5). Trống là đồi chưa vẽ trên bản đồ.
-- Dùng số riêng để đổi tên đồi thì bản đồ không mất
ALTER TABLE hills ADD COLUMN map_number SMALLINT;
ALTER TABLE hills ADD CONSTRAINT uq_hills_map_number UNIQUE (map_number);
ALTER TABLE hills ADD CONSTRAINT chk_hills_map_number CHECK (map_number > 0);
UPDATE hills h SET map_number = n FROM generate_series(1, 5) AS n WHERE h.name = 'Đồi ' || n;

-- Hy cho biết 27/12/2026: đồi 5 còn là đất rừng. Ẩn lô tạm của đồi này nếu chưa ghi việc nào.
-- Khi bắt đầu trồng thì bật lại ở màn hình Vườn
UPDATE plots p SET is_active = FALSE, updated_at = now()
FROM hills h
WHERE h.id = p.hill_id AND h.map_number = 5
  AND NOT EXISTS (SELECT 1 FROM work_orders o WHERE o.plot_id = p.id);
