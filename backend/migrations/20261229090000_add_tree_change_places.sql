-- Cây nào chết: vị trí và ảnh. Dặm vào chỗ nào thì nối tới dòng cây chết đó
ALTER TABLE tree_changes
    ADD COLUMN place          TEXT NOT NULL DEFAULT '',
    ADD COLUMN photo          BYTEA,
    ADD COLUMN thumbnail      BYTEA,
    -- Trống: dòng cây chết, hoặc trồng thêm ở chỗ khác
    ADD COLUMN dead_change_id UUID REFERENCES tree_changes (id),
    ADD CONSTRAINT chk_tree_changes_photo CHECK (
        (photo IS NULL) = (thumbnail IS NULL)
        AND octet_length(photo) BETWEEN 1 AND 1500000
        AND octet_length(thumbnail) BETWEEN 1 AND 60000
    ),
    ADD CONSTRAINT chk_tree_changes_dead_change CHECK (dead_change_id IS NULL OR kind = 'replanted');
CREATE INDEX idx_tree_changes_dead_change_id ON tree_changes (dead_change_id);

-- Mỗi dòng cây chết còn bao nhiêu cây chưa dặm. Dòng trồng dặm luôn là 0
CREATE VIEW tree_missing AS
SELECT c.id, c.plot_id,
       CASE
           WHEN c.kind = 'dead' THEN c.quantity - COALESCE(
               (SELECT SUM(r.quantity) FROM tree_changes r WHERE r.dead_change_id = c.id), 0
           )::int
           ELSE 0
       END AS missing
FROM tree_changes c;
