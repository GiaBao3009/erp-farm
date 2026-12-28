-- Cẩm nang: các giai đoạn của cây. Danh sách cố định, thêm giai đoạn thì viết migration mới
CREATE TABLE guide_stages (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    code       TEXT NOT NULL,
    name       TEXT NOT NULL,
    -- young: cây con. fruiting: cây đã cho trái, hết giai đoạn cuối thì quay lại giai đoạn đầu
    tree_group TEXT NOT NULL,
    position   SMALLINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_guide_stages_code UNIQUE (code),
    CONSTRAINT uq_guide_stages_position UNIQUE (position),
    CONSTRAINT chk_guide_stages_tree_group CHECK (tree_group IN ('young', 'fruiting'))
);

-- Việc nên làm trong một giai đoạn. Người dùng thêm, sửa, xóa được
CREATE TABLE guide_tasks (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    stage_id   UUID NOT NULL REFERENCES guide_stages (id),
    name       TEXT NOT NULL,
    -- Cùng danh sách với nhật ký canh tác và việc khoán
    kind       TEXT NOT NULL,
    note       TEXT NOT NULL DEFAULT '',
    -- Thứ tự nên làm trong giai đoạn
    position   INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT chk_guide_tasks_kind CHECK (kind IN (
        'fertilizing', 'spraying', 'watering', 'pruning', 'mowing', 'flower_treatment', 'other'
    ))
);
CREATE UNIQUE INDEX uq_guide_tasks_stage_id_name ON guide_tasks (stage_id, lower(name));

-- Đồi đang ở giai đoạn nào. Chưa có dòng là chưa chọn
CREATE TABLE hill_stages (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    hill_id    UUID NOT NULL REFERENCES hills (id) ON DELETE CASCADE,
    stage_id   UUID NOT NULL REFERENCES guide_stages (id),
    -- Nhật ký từ ngày này trở đi mới tính là đã làm trong giai đoạn
    started_on DATE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_hill_stages_hill_id UNIQUE (hill_id)
);
CREATE INDEX idx_hill_stages_stage_id ON hill_stages (stage_id);

INSERT INTO guide_stages (code, name, tree_group, position) VALUES
    ('young_1', 'Cây con năm 1', 'young', 1),
    ('young_2_3', 'Cây con năm 2 và 3', 'young', 2),
    ('young_4', 'Cây con năm 4', 'young', 3),
    ('after_harvest', 'Phục hồi sau thu hoạch', 'fruiting', 4),
    ('flower_induction', 'Tạo mầm hoa', 'fruiting', 5),
    ('flowering', 'Ra hoa', 'fruiting', 6),
    ('fruit_growth', 'Nuôi trái', 'fruiting', 7),
    ('before_harvest', 'Trước thu hoạch', 'fruiting', 8);

-- Bản nháp, tóm tắt từ sổ tay canh tác sầu riêng của Cục Trồng trọt. Không ghi liều lượng và tên thuốc.
-- Chủ vườn xem lại và sửa trên màn hình Cẩm nang
INSERT INTO guide_tasks (stage_id, position, name, kind, note)
SELECT s.id, t.position, t.name, t.kind, t.note
FROM (VALUES
    ('young_1', 1, 'Tỉa chồi gốc ghép, tạo tán', 'pruning', 'Bỏ chồi mọc từ gốc ghép, cành mọc đứng, cành che khuất. Giữ một thân chính.'),
    ('young_1', 2, 'Bón phân hữu cơ', 'fertilizing', 'Mỗi năm một lần.'),
    ('young_1', 3, 'Bón phân NPK', 'fertilizing', 'Chia 6 đến 9 lần trong năm, bắt đầu sau đợt lá non đầu tiên.'),
    ('young_1', 4, 'Bón vôi', 'fertilizing', 'Đầu mùa mưa. Đất có pH trên 6,5 thì không bón.'),
    ('young_1', 5, 'Tưới giữ ẩm cho cây con', 'watering', 'Tưới đủ để cây mới trồng không chết, đừng để úng.'),
    ('young_1', 6, 'Kiểm tra thoát nước, thối rễ', 'other', 'Xem gốc có đọng nước, xì mủ, cháy lá không.'),
    ('young_2_3', 1, 'Tỉa cành, tạo tán', 'pruning', 'Bỏ cành mọc đứng, cành quá sát nhau, cành che khuất.'),
    ('young_2_3', 2, 'Bón phân hữu cơ', 'fertilizing', 'Mỗi năm một lần.'),
    ('young_2_3', 3, 'Bón phân NPK', 'fertilizing', 'Chia 4 đến 6 lần trong năm.'),
    ('young_2_3', 4, 'Bón vôi', 'fertilizing', 'Đầu mùa mưa. Đất có pH trên 6,5 thì không bón.'),
    ('young_2_3', 5, 'Kiểm tra thoát nước, thối rễ', 'other', 'Xem gốc có đọng nước, xì mủ, cháy lá không.'),
    ('young_4', 1, 'Tỉa cành, tạo tán', 'pruning', 'Bỏ cành mọc đứng, cành quá sát nhau, cành che khuất.'),
    ('young_4', 2, 'Bón phân hữu cơ', 'fertilizing', 'Mỗi năm một lần.'),
    ('young_4', 3, 'Bón phân NPK', 'fertilizing', 'Chia 4 lần trong năm.'),
    ('young_4', 4, 'Bón vôi', 'fertilizing', 'Đầu mùa mưa. Đất có pH trên 6,5 thì không bón.'),
    ('young_4', 5, 'Kiểm tra thoát nước, thối rễ', 'other', 'Xem gốc có đọng nước, xì mủ, cháy lá không.'),
    ('after_harvest', 1, 'Tỉa cành sau thu hoạch', 'pruning', 'Bỏ cành vượt, cành yếu, cành sâu bệnh, cành quá thấp. Bôi keo vào vết cắt.'),
    ('after_harvest', 2, 'Bón vôi', 'fertilizing', 'Đất có pH trên 6,5 thì không bón.'),
    ('after_harvest', 3, 'Bón phân hữu cơ', 'fertilizing', 'Bón một lần hoặc chia 3 lần.'),
    ('after_harvest', 4, 'Bón phân NPK phục hồi', 'fertilizing', 'Chia 3 lần: sau thu hoạch, khi đợt lá 1 già, khi đợt lá 2 già.'),
    ('flower_induction', 1, 'Bón phân tạo mầm hoa', 'fertilizing', 'Khi đợt lá thứ 3 được khoảng 3 tuần.'),
    ('flower_induction', 2, 'Dọn gốc, tháo cạn mương', 'other', 'Khoảng 30 đến 40 ngày sau khi bón phân tạo mầm.'),
    ('flower_induction', 3, 'Ngừng tưới, tạo khô', 'watering', 'Khoảng 7 đến 14 ngày.'),
    ('flower_induction', 4, 'Tưới lại khi thấy mắt cua', 'watering', 'Khi mầm hoa dài khoảng 0,5 cm, tưới cách ngày rồi tăng dần.'),
    ('flowering', 1, 'Bón phân nuôi hoa', 'fertilizing', 'Chia 3 lần, lần cuối trước khi hoa nở khoảng 10 ngày.'),
    ('flowering', 2, 'Tỉa hoa', 'pruning', 'Giữ một đợt hoa, các chùm cách nhau 20 đến 30 cm.'),
    ('flowering', 3, 'Giảm nước trước khi hoa nở', 'watering', 'Khoảng 1 tuần trước khi hoa nở.'),
    ('flowering', 4, 'Thụ phấn bổ sung', 'other', 'Buổi tối, 3 đến 5 đêm khi hoa nở rộ.'),
    ('flowering', 5, 'Kiểm tra sâu đục hoa', 'other', 'Sâu có thể tấn công từ lúc ra hoa.'),
    ('fruit_growth', 1, 'Tỉa trái lần 1', 'pruning', 'Tuần 3 đến 4 sau khi hoa nở. Bỏ trái méo, trái sâu bệnh, chùm quá dày.'),
    ('fruit_growth', 2, 'Tỉa trái lần 2', 'pruning', 'Tuần 6 đến 8 sau khi hoa nở.'),
    ('fruit_growth', 3, 'Bón phân nuôi trái', 'fertilizing', 'Chia 3 lần: 2, 4 và 6 tuần sau khi đậu trái.'),
    ('fruit_growth', 4, 'Tăng dần nước tưới', 'watering', 'Tăng từ từ về mức bình thường, đừng tăng đột ngột.'),
    ('fruit_growth', 5, 'Kiểm tra rệp sáp, nhện đỏ, thối trái', 'other', 'Trái bị nặng thì tỉa bỏ.'),
    ('before_harvest', 1, 'Bón kali trước thu hoạch', 'fertilizing', '3 đến 4 tuần trước khi cắt trái.'),
    ('before_harvest', 2, 'Kiểm tra ngày cách ly thuốc', 'other', 'Xem Nhật ký, đồi còn cách ly thì chưa cắt trái.'),
    ('before_harvest', 3, 'Kiểm tra độ già của trái', 'other', 'Ri6 khoảng 85 đến 100 ngày sau khi hoa nở, Dona khoảng 110 đến 130 ngày.')
) AS t (stage_code, position, name, kind, note)
JOIN guide_stages s ON s.code = t.stage_code;
