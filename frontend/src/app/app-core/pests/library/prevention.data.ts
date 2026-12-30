import {
  PROCESS_2025,
  FARMER_GUIDE,
  PEST_PROCESS_2021,
  ACIAR,
  FLOOD_RECOVERY,
  cite,
} from '~/shared/pest-library/sources';

import { AdviceCard } from './library.type';

// Phòng bệnh cho cả vườn, lấy từ tài liệu, có số trang
export const PREVENTION: AdviceCard[] = [
  {
    title: 'Đất và nước',
    steps: [
      'Làm rãnh thoát nước, không để nước đọng quanh gốc',
      'Phủ gốc bằng rơm hoặc cỏ khô, dày 10 đến 20 cm',
      'Tưới vừa đủ ẩm, đừng xịt nước vào thân',
    ],
    sources: [cite(PROCESS_2025, '6, 12, 13'), cite(ACIAR, '163, 164')],
  },
  {
    title: 'Tỉa cành, dọn vườn',
    steps: [
      'Sau thu hoạch cắt cành khô, cành bệnh, cành khuất nắng, làm lúc trời nắng',
      'Đem cành bệnh, trái thối đi tiêu hủy',
      'Trước mùa mưa đào hố gom lá rụng',
    ],
    sources: [cite(PEST_PROCESS_2021, '2, 3'), cite(PROCESS_2025, '8, 14')],
  },
  {
    title: 'Phân và vôi',
    steps: [
      'Trước mùa mưa bón phân hữu cơ hoai với nấm Trichoderma',
      'Đất chua, pH dưới 5 thì bón vôi. pH trên 6,5 thì không bón',
      'Cuối mùa khô quét vôi lên gốc, cao từ 0,5 đến 1,2 m',
    ],
    sources: [cite(PROCESS_2025, '7, 13, 14'), cite(PEST_PROCESS_2021, '3, 4')],
  },
  {
    title: 'Cỏ và thiên địch',
    steps: [
      'Giữ cỏ trong vườn, cắt 4 đến 5 đợt mỗi năm',
      'Không dùng thuốc trừ cỏ',
      'Giữ bọ rùa, kiến vàng, nhện ăn mồi, ong ký sinh',
    ],
    sources: [cite(PROCESS_2025, '16, 17')],
  },
  {
    title: 'Lúc trồng, trồng dặm',
    steps: [
      'Mua cây giống khỏe ở chỗ uy tín',
      'Không trồng xen mãng cầu, chôm chôm vì dễ lây rệp sáp',
      'Không trồng dừa, cao su chắn gió vì dễ lây nấm xì mủ',
    ],
    sources: [cite(PEST_PROCESS_2021, '2'), cite(PROCESS_2025, '15'), cite(FARMER_GUIDE, '12, 15')],
  },
  {
    title: 'Khi đi thăm vườn, phun thuốc',
    steps: [
      'Đi thăm vườn thường xuyên để thấy bệnh sớm',
      'Đổi nhóm thuốc giữa các lần phun',
      'Giữ đúng số ngày cách ly ghi trên nhãn',
    ],
    sources: [cite(FARMER_GUIDE, '35'), cite(PROCESS_2025, '17')],
  },
  {
    title: 'Lịch theo tháng ở Tây Nguyên',
    steps: [
      'Tháng 1, 2: tỉa bớt chùm hoa dày, xem cây có héo ngọn không',
      'Tháng 3 đến 8: canh rệp sáp và sâu đục trái',
      'Tháng 4, đầu tháng 5: bón phân hữu cơ hoai, gom lá rụng',
      'Tháng 5 đến 11: canh nứt thân xì mủ',
      'Tháng 9, 10: tỉa cành sau thu hoạch',
      'Tháng 11: phun nấm, vi khuẩn có lợi để ngừa héo ngọn',
      'Vườn ra hoa lệch vụ thì tính theo giai đoạn cây',
    ],
    sources: [cite(PEST_PROCESS_2021, '2 đến 5')],
  },
  {
    title: 'Khi vườn bị ngập',
    steps: [
      'Thoát nước ngay, rễ non hư sau 12 đến 24 giờ',
      'Chỉ xới nhẹ mặt đất, không xới sâu',
      'Tỉa bớt 15 đến 30% lá, cành nhỏ, cành bệnh',
      'Chờ rễ hồi, khoảng 20 đến 30 ngày, mới bón phân hóa học vào gốc',
      'Theo dõi thêm 2 đến 3 tháng, lá vàng hoặc đọt héo thì hỏi kỹ sư',
    ],
    sources: [cite(FLOOD_RECOVERY)],
  },
];
