-- Tháng trồng, để tính tuổi cây và tự chọn giai đoạn trong Cẩm nang (Hy yêu cầu 29/12/2026)
ALTER TABLE plots
    ADD COLUMN planting_month INTEGER,
    ADD CONSTRAINT chk_plots_planting_month CHECK (
        planting_month IS NULL
        OR (planting_month BETWEEN 1 AND 12 AND planting_year IS NOT NULL)
    );

-- Số tháng tuổi, theo giờ Việt Nam. Trống khi chưa đủ tháng và năm trồng
CREATE FUNCTION tree_age_months(planting_year INTEGER, planting_month INTEGER) RETURNS INTEGER
LANGUAGE sql STABLE
RETURN (EXTRACT(YEAR FROM now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::int - planting_year) * 12
    + EXTRACT(MONTH FROM now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::int - planting_month;

-- Giai đoạn cây con ứng với tuổi nào: từ from_month tới trước to_month. Cây cho trái thì để trống
ALTER TABLE guide_stages
    ADD COLUMN from_month INTEGER,
    ADD COLUMN to_month   INTEGER,
    ADD CONSTRAINT chk_guide_stages_months CHECK (
        (from_month IS NULL) = (to_month IS NULL) AND (from_month IS NULL OR from_month < to_month)
    );
UPDATE guide_stages AS s
SET from_month = m.from_month, to_month = m.to_month
FROM (VALUES ('young_1', 0, 12), ('young_2_3', 12, 36), ('young_4', 36, 48))
    AS m (code, from_month, to_month)
WHERE s.code = m.code;

-- Giai đoạn thật của mỗi đồi:
-- 1. Người dùng đã chọn giai đoạn cho trái thì theo người dùng
-- 2. Biết tháng trồng thì theo tuổi cây. Quá năm 4 thì trống, chờ người dùng chọn giai đoạn cho trái
-- 3. Chưa biết tháng trồng thì theo người dùng
CREATE VIEW hill_current_stages AS
SELECT h.id AS hill_id,
       a.age_months,
       CASE WHEN a.is_by_age THEN young.id ELSE chosen.id END AS stage_id,
       CASE
           WHEN a.is_by_age THEN
               (make_date(p.planting_year, p.planting_month, 1)
                   + make_interval(months => young.from_month))::date
           ELSE s.started_on
       END AS started_on,
       a.is_by_age AND young.id IS NOT NULL AS is_by_age
FROM hills h
LEFT JOIN plots p ON p.hill_id = h.id
LEFT JOIN hill_stages s ON s.hill_id = h.id
LEFT JOIN guide_stages chosen ON chosen.id = s.stage_id
CROSS JOIN LATERAL (
    SELECT tree_age_months(p.planting_year, p.planting_month) AS age_months,
           p.planting_month IS NOT NULL AND chosen.tree_group IS DISTINCT FROM 'fruiting'
               AS is_by_age
) a
LEFT JOIN guide_stages young
       ON a.age_months >= young.from_month AND a.age_months < young.to_month;
