-- Phân loại thuốc trong kho để xoay tua, chống lờn. Hy chốt 28/12/2026
-- Hoạt chất ghi trên nhãn, nhiều chất thì cách nhau bằng dấu phẩy. Chỉ có ở thuốc
ALTER TABLE supplies ADD COLUMN active_ingredients TEXT NOT NULL DEFAULT '';
-- Trị gì: caterpillar sâu, planthopper rầy, mite nhện đỏ, fungus nấm, thrips bọ trĩ, aphid rệp
ALTER TABLE supplies ADD COLUMN pests TEXT[] NOT NULL DEFAULT '{}';
-- Nhóm cơ chế tác động, dạng 'IRAC 4A' (thuốc sâu, rầy, nhện) hoặc 'FRAC 3' (thuốc nấm)
ALTER TABLE supplies ADD COLUMN moa_groups TEXT[] NOT NULL DEFAULT '{}';
-- Ảnh nhỏ để nhận ra vật tư, JPEG đã thu nhỏ trên máy người dùng
ALTER TABLE supplies ADD COLUMN photo BYTEA;
ALTER TABLE supplies ADD COLUMN photo_at TIMESTAMPTZ;
ALTER TABLE supplies ADD CONSTRAINT chk_supplies_medicine CHECK (
    category = 'pesticide'
    OR (active_ingredients = '' AND pests = '{}' AND moa_groups = '{}')
);
ALTER TABLE supplies ADD CONSTRAINT chk_supplies_pests CHECK (
    pests <@ ARRAY['caterpillar', 'planthopper', 'mite', 'fungus', 'thrips', 'aphid', 'other']
);
ALTER TABLE supplies ADD CONSTRAINT chk_supplies_photo CHECK (
    (photo IS NULL) = (photo_at IS NULL) AND octet_length(photo) BETWEEN 1 AND 60000
);

-- Bảng tra hoạt chất ra nhóm. Nguồn: danh sách phân nhóm của IRAC và FRAC, đối chiếu 28/12/2026.
-- Chất chưa có trong bảng thì người dùng tự nhập nhóm. Thêm chất thì viết migration mới
CREATE TABLE moa_ingredients (
    id         UUID PRIMARY KEY DEFAULT uuidv7(),
    -- Tên tiếng Anh viết thường
    name       TEXT NOT NULL,
    moa_group  TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT uq_moa_ingredients_name UNIQUE (name),
    CONSTRAINT chk_moa_ingredients_name CHECK (name = lower(name))
);
INSERT INTO moa_ingredients (name, moa_group) VALUES
    ('abamectin', 'IRAC 6'),
    ('emamectin benzoate', 'IRAC 6'),
    ('emamectin', 'IRAC 6'),
    ('imidacloprid', 'IRAC 4A'),
    ('acetamiprid', 'IRAC 4A'),
    ('thiamethoxam', 'IRAC 4A'),
    ('clothianidin', 'IRAC 4A'),
    ('dinotefuran', 'IRAC 4A'),
    ('nitenpyram', 'IRAC 4A'),
    ('sulfoxaflor', 'IRAC 4C'),
    ('flupyradifurone', 'IRAC 4D'),
    ('spinosad', 'IRAC 5'),
    ('spinetoram', 'IRAC 5'),
    ('fipronil', 'IRAC 2B'),
    ('cypermethrin', 'IRAC 3A'),
    ('lambda-cyhalothrin', 'IRAC 3A'),
    ('deltamethrin', 'IRAC 3A'),
    ('permethrin', 'IRAC 3A'),
    ('bifenthrin', 'IRAC 3A'),
    ('methomyl', 'IRAC 1A'),
    ('carbosulfan', 'IRAC 1A'),
    ('fenobucarb', 'IRAC 1A'),
    ('carbaryl', 'IRAC 1A'),
    ('profenofos', 'IRAC 1B'),
    ('quinalphos', 'IRAC 1B'),
    ('dimethoate', 'IRAC 1B'),
    ('malathion', 'IRAC 1B'),
    ('buprofezin', 'IRAC 16'),
    ('pymetrozine', 'IRAC 9B'),
    ('pyriproxyfen', 'IRAC 7C'),
    ('lufenuron', 'IRAC 15'),
    ('novaluron', 'IRAC 15'),
    ('hexythiazox', 'IRAC 10A'),
    ('clofentezine', 'IRAC 10A'),
    ('etoxazole', 'IRAC 10B'),
    ('propargite', 'IRAC 12C'),
    ('diafenthiuron', 'IRAC 12A'),
    ('chlorfenapyr', 'IRAC 13'),
    ('cartap', 'IRAC 14'),
    ('indoxacarb', 'IRAC 22A'),
    ('metaflumizone', 'IRAC 22B'),
    ('spirotetramat', 'IRAC 23'),
    ('spirodiclofen', 'IRAC 23'),
    ('spiromesifen', 'IRAC 23'),
    ('chlorantraniliprole', 'IRAC 28'),
    ('cyantraniliprole', 'IRAC 28'),
    ('flubendiamide', 'IRAC 28'),
    ('flonicamid', 'IRAC 29'),
    ('pyridaben', 'IRAC 21A'),
    ('fenpyroximate', 'IRAC 21A'),
    ('tolfenpyrad', 'IRAC 21A'),
    ('bifenazate', 'IRAC 20D'),
    ('bacillus thuringiensis', 'IRAC 11A'),
    ('methoxyfenozide', 'IRAC 18'),
    ('tebufenozide', 'IRAC 18'),
    ('azadirachtin', 'IRAC UN'),
    ('azoxystrobin', 'FRAC 11'),
    ('pyraclostrobin', 'FRAC 11'),
    ('trifloxystrobin', 'FRAC 11'),
    ('kresoxim-methyl', 'FRAC 11'),
    ('difenoconazole', 'FRAC 3'),
    ('propiconazole', 'FRAC 3'),
    ('tebuconazole', 'FRAC 3'),
    ('hexaconazole', 'FRAC 3'),
    ('mancozeb', 'FRAC M03'),
    ('propineb', 'FRAC M03'),
    ('chlorothalonil', 'FRAC M05'),
    ('copper', 'FRAC M01'),
    ('sulphur', 'FRAC M02'),
    ('sulfur', 'FRAC M02'),
    ('captan', 'FRAC M04'),
    ('metalaxyl', 'FRAC 4'),
    ('dimethomorph', 'FRAC 40'),
    ('mandipropamid', 'FRAC 40'),
    ('cymoxanil', 'FRAC 27'),
    ('fosetyl', 'FRAC P07'),
    ('phosphorous acid', 'FRAC P07'),
    ('validamycin', 'FRAC U18'),
    ('carbendazim', 'FRAC 1'),
    ('thiophanate-methyl', 'FRAC 1'),
    ('isoprothiolane', 'FRAC 6'),
    ('tricyclazole', 'FRAC 16.1'),
    ('fluopicolide', 'FRAC 43'),
    ('cyazofamid', 'FRAC 21'),
    ('kasugamycin', 'FRAC 24'),
    ('streptomycin', 'FRAC 25'),
    ('boscalid', 'FRAC 7'),
    ('fluxapyroxad', 'FRAC 7'),
    ('iprodione', 'FRAC 2'),
    ('trichoderma', 'FRAC BM02');
