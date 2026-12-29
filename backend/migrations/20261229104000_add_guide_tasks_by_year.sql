-- Bổ sung Cẩm nang cho cây con theo năm tuổi. BẢN NHÁP, chờ chủ vườn duyệt.
-- Nguồn, link và ngày xem của từng mục: docx/knowledge/cam-nang.md. Không ghi liều lượng và tên thuốc
INSERT INTO guide_tasks (stage_id, position, name, kind, note)
SELECT s.id, t.position, t.name, t.kind, t.note
FROM (VALUES
    ('young_1', 7, 'Cắm cọc, che bóng cho cây mới trồng', 'other', 'Buộc cây vào cọc để gió không lay gốc. Che bớt nắng, đừng che quá nửa. Nguồn: sổ tay Cục Trồng trọt; báo Nông nghiệp và Môi trường.'),
    ('young_1', 8, 'Tủ gốc giữ ẩm', 'other', 'Phủ rơm, cỏ khô quanh gốc vào mùa khô. Nguồn: báo Nông nghiệp và Môi trường.'),
    ('young_1', 9, 'Làm cỏ', 'mowing', 'Cục Bảo vệ thực vật: làm thường xuyên cho mặt đất thoáng. Nhà vườn ở Bảo Lâm (báo Dân Việt): để cỏ mọc, cắt sát đất rồi ủ vào gốc giữ ẩm.'),
    ('young_1', 10, 'Kiểm tra rầy nhảy trên lá non', 'other', 'Xem mỗi khi cây ra đọt. Lá non méo, không xòe được là dấu hiệu có rầy. Nguồn: Cục Bảo vệ thực vật.'),
    ('young_2_3', 6, 'Tưới mùa khô', 'watering', 'Tưới theo độ ẩm của đất, đừng để úng. Nguồn: sổ tay Cục Trồng trọt.'),
    ('young_2_3', 7, 'Tủ gốc giữ ẩm', 'other', 'Phủ rơm, cỏ khô quanh gốc vào mùa khô. Nguồn: báo Nông nghiệp và Môi trường.'),
    ('young_2_3', 8, 'Làm cỏ', 'mowing', 'Cục Bảo vệ thực vật: làm thường xuyên cho mặt đất thoáng. Nhà vườn ở Bảo Lâm (báo Dân Việt): để cỏ mọc, cắt sát đất rồi ủ vào gốc giữ ẩm.'),
    ('young_2_3', 9, 'Kiểm tra rầy nhảy trên lá non', 'other', 'Xem mỗi khi cây ra đọt. Lá non méo, không xòe được là dấu hiệu có rầy. Nguồn: Cục Bảo vệ thực vật.'),
    ('young_2_3', 10, 'Ngắt hoa ra sớm', 'other', 'Một nhà vườn 1.200 cây ở Bảo Lâm, Lâm Đồng (báo Dân Việt) ngắt hết hoa trong 4 năm đầu để cây dồn sức lớn. Chưa thấy cơ quan nhà nước khuyến cáo việc này.'),
    ('young_4', 6, 'Tưới mùa khô', 'watering', 'Tưới theo độ ẩm của đất, đừng để úng. Nguồn: sổ tay Cục Trồng trọt.'),
    ('young_4', 7, 'Làm cỏ', 'mowing', 'Cục Bảo vệ thực vật: làm thường xuyên cho mặt đất thoáng. Nhà vườn ở Bảo Lâm (báo Dân Việt): để cỏ mọc, cắt sát đất rồi ủ vào gốc giữ ẩm.'),
    ('young_4', 8, 'Kiểm tra rầy nhảy trên lá non', 'other', 'Xem mỗi khi cây ra đọt. Lá non méo, không xòe được là dấu hiệu có rầy. Nguồn: Cục Bảo vệ thực vật.'),
    ('young_4', 9, 'Ngắt hoa ra sớm', 'other', 'Một nhà vườn 1.200 cây ở Bảo Lâm, Lâm Đồng (báo Dân Việt) ngắt hết hoa trong 4 năm đầu để cây dồn sức lớn. Chưa thấy cơ quan nhà nước khuyến cáo việc này. Có giống cho trái từ năm 4, nên chủ vườn tự quyết.')
) AS t (stage_code, position, name, kind, note)
JOIN guide_stages s ON s.code = t.stage_code
-- Chủ vườn đã tự thêm việc cùng tên thì giữ của chủ vườn
ON CONFLICT DO NOTHING;

-- Mỗi giai đoạn chỉ để một việc tỉa cành: có hai việc cùng loại thì nhật ký không ghi rõ tên sẽ không được
-- tính là đã làm. Vì vậy cắt cành khô, cành bệnh ghi chung vào mục tỉa cành.
-- Chỗ các nguồn nói khác nhau thì ghi cả hai. Mục nào chủ vườn đã sửa thì không đụng tới
UPDATE guide_tasks g
SET note = t.new_note, updated_at = now()
FROM (VALUES
    ('young_1', 'Tỉa chồi gốc ghép, tạo tán',
        'Bỏ chồi mọc từ gốc ghép, cành mọc đứng, cành che khuất. Giữ một thân chính.',
        'Sổ tay Cục Trồng trọt: làm từ năm 1, bỏ chồi gốc ghép, cành mọc đứng, cành che khuất, giữ một thân chính. Nguồn khác (agri.vn): năm 1 và 2 chỉ tỉa nhẹ. Cục Bảo vệ thực vật: cắt cả cành khô, cành bệnh vào ngày nắng, đem tiêu hủy.'),
    ('young_2_3', 'Tỉa cành, tạo tán',
        'Bỏ cành mọc đứng, cành quá sát nhau, cành che khuất.',
        'Sổ tay Cục Trồng trọt: bỏ cành mọc đứng, cành quá sát nhau, cành che khuất. Nguồn khác (agri.vn): năm 2 chỉ tỉa nhẹ. Cục Bảo vệ thực vật: cắt cả cành khô, cành bệnh vào ngày nắng, đem tiêu hủy.'),
    ('young_4', 'Tỉa cành, tạo tán',
        'Bỏ cành mọc đứng, cành quá sát nhau, cành che khuất.',
        'Sổ tay Cục Trồng trọt: bỏ cành mọc đứng, cành quá sát nhau, cành che khuất. Cục Bảo vệ thực vật: cắt cả cành khô, cành bệnh vào ngày nắng, đem tiêu hủy.'),
    ('young_4', 'Bón phân NPK',
        'Chia 4 lần trong năm.',
        'Sổ tay Cục Trồng trọt: chia 4 lần trong năm. Báo Nông nghiệp và Môi trường: 4 đến 5 lần.')
) AS t (stage_code, name, old_note, new_note)
JOIN guide_stages s ON s.code = t.stage_code
WHERE g.stage_id = s.id AND g.name = t.name AND g.note = t.old_note;
