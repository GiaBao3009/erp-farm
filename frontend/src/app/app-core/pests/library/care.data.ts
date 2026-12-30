import { HANDBOOK, PEST_PROCESS_2021, VIETGAP, cite } from '~/shared/pest-library/sources';
import { SourceLink } from '~/shared/pest-library/library.type';
import { CareYear } from './library.type';

// Năm vườn đang ở, mở sẵn trong Chăm sóc (Hy nhắn 30/12/2026). Sang năm thì đổi số này
export const CURRENT_YEAR = '2';

const HOME_GROWER: SourceLink = {
  label:
    'Riêng việc ngắt hoa sớm: kinh nghiệm một nhà vườn ở Bảo Lâm, báo Dân Việt 2023, không phải khuyến cáo',
  url: 'https://danviet.vn/trong-giong-sau-rieng-kho-tinh-vi-sao-nhung-nam-dau-phai-ngat-bo-het-hoa-cay-cao-4m-la-cam-ngon-20230604160041955.htm',
};

// Chăm sóc theo từng năm. Lượng phân là mức tham khảo cho một cây, cả năm, chép nguyên từ tài liệu
export const CARE_YEARS: CareYear[] = [
  {
    year: '1',
    label: 'Năm 1',
    heading: 'Năm 1: cho cây sống và bám đất',
    cards: [
      {
        title: 'Việc chính',
        steps: [
          'Trồng đầu mùa mưa, Tây Nguyên khoảng tháng 6 đến 8',
          'Cắm cọc giữ cây, che bớt nắng nhưng không quá một nửa',
          'Ra đợt lá non đầu tiên mới bón NPK',
          'Bón phân chuồng hoai mỗi năm một lần',
          'Bỏ chồi mọc từ gốc ghép, giữ một thân thẳng',
        ],
      },
      {
        title: 'Đừng làm',
        steps: ['Đừng để cây khô, cũng đừng để nước đọng ở gốc', 'Đừng bón phân chuồng còn tươi'],
      },
    ],
    fertilizer: [
      { label: 'Số lần bón NPK', amount: '6 đến 9 lần' },
      { label: 'Urê', amount: '435 đến 652 g' },
      { label: 'Lân', amount: '625 đến 1.250 g' },
      { label: 'Kali', amount: '200 đến 400 g' },
      { label: 'Phân chuồng hoai', amount: '10 đến 20 kg' },
      { label: 'Vôi, đầu mùa mưa', amount: '0,5 đến 1 kg' },
    ],
    sources: [cite(HANDBOOK, '20, 21, 25, 26'), cite(VIETGAP, '41, 42, 46')],
  },
  {
    year: '2',
    label: 'Năm 2',
    heading: 'Năm 2: nuôi tán và bộ rễ',
    cards: [
      {
        title: 'Việc chính',
        steps: [
          'Bón NPK rải quanh gốc theo mép tán rồi tưới',
          'Phân chuồng hoai ủ nấm có lợi, bón một lần trước mùa mưa',
          'Giữ một thân thẳng, cành ngang đều các hướng. Bỏ cành mọc đứng, cành sát nhau, cành bệnh',
          'Khoảng 2 tháng xem lại cành một lần',
          'Phủ rơm, cỏ khô dày 10 đến 20 cm, chừa hở quanh gốc',
        ],
      },
      {
        title: 'Theo mùa ở Tây Nguyên',
        steps: [
          'Tháng 12 đến 4: tưới theo độ ẩm đất, canh rầy nhảy và nhện đỏ lúc ra đọt',
          'Tháng 4, đầu tháng 5: bón phân chuồng, khơi rãnh thoát nước',
          'Đầu mùa mưa: đo pH rồi bón vôi, trên 6,5 thì không bón',
          'Tháng 5 đến 11: xem gốc có chảy nhựa không',
          'Tháng 11 đến 2: canh khô cành, héo ngọn',
        ],
      },
      {
        title: 'Đừng làm',
        steps: [
          'Đừng để nước đọng ở gốc, đừng phủ rơm sát thân',
          'Đừng bón phân chuồng còn tươi',
          'Đừng trồng xen đu đủ, dứa, ca cao, cao su vì dễ lây xì mủ',
          'Có hoa sớm thì có nhà vườn ngắt bỏ cho cây lớn. Tài liệu của Cục không nói việc này, vườn tự quyết',
        ],
      },
    ],
    fertilizer: [
      { label: 'Số lần bón NPK', amount: '4 đến 6 lần' },
      { label: 'Urê', amount: '652 đến 978 g' },
      { label: 'Lân', amount: '1.250 đến 1.875 g' },
      { label: 'Kali', amount: '400 đến 600 g' },
      { label: 'Phân chuồng hoai', amount: '10 đến 20 kg' },
      { label: 'Vôi, đầu mùa mưa', amount: '0,5 đến 1 kg' },
    ],
    sources: [
      cite(HANDBOOK, '20 đến 22, 25, 26'),
      cite(VIETGAP, '42, 45, 46, 58'),
      cite(PEST_PROCESS_2021, '2 đến 5'),
      HOME_GROWER,
    ],
  },
  {
    year: '3',
    label: 'Năm 3',
    heading: 'Năm 3: tán rộng, thân cứng',
    cards: [
      {
        title: 'Việc chính',
        steps: [
          'Làm như năm 2, lượng phân tăng thêm',
          'Tỉa cho cành thưa dần, các cành chính cách nhau trên 30 cm',
          'Ri6 có thể ra trái từ năm 3, 4. Có hoa thì hỏi kỹ sư nên để hay bỏ',
        ],
      },
    ],
    fertilizer: [
      { label: 'Số lần bón NPK', amount: '4 đến 6 lần' },
      { label: 'Urê', amount: '978 đến 1.304 g' },
      { label: 'Lân', amount: '1.875 đến 2.500 g' },
      { label: 'Kali', amount: '700 đến 1.000 g' },
      { label: 'Phân chuồng hoai', amount: 'Tài liệu không ghi riêng' },
      { label: 'Vôi, đầu mùa mưa', amount: '0,5 đến 1 kg' },
    ],
    sources: [cite(HANDBOOK, '16, 21'), cite(VIETGAP, '39, 46')],
  },
  {
    year: '4',
    label: 'Năm 4',
    heading: 'Năm 4: chuẩn bị cho trái',
    cards: [
      {
        title: 'Việc chính',
        steps: [
          'Phân chuồng tăng lên, NPK chia 4 lần',
          'Bỏ cành thấp dưới 70 cm, dọn trong tán cho thoáng',
          'Xem lại chỗ tưới và rãnh thoát nước, vì lúc làm hoa cần để khô rồi tưới lại',
          'Dona thường có trái sau 4 đến 5 năm',
        ],
      },
    ],
    fertilizer: [
      { label: 'Số lần bón NPK', amount: '4 lần' },
      { label: 'Urê', amount: '1.522 đến 1.957 g' },
      { label: 'Lân', amount: '2.500 đến 3.125 g' },
      { label: 'Kali', amount: '1.200 đến 1.400 g' },
      { label: 'Phân chuồng hoai', amount: '25 đến 30 kg' },
      { label: 'Vôi, đầu mùa mưa', amount: '0,5 đến 1 kg' },
    ],
    sources: [cite(HANDBOOK, '17, 20, 21, 26, 27'), cite(VIETGAP, '42')],
  },
  {
    year: '5',
    label: 'Có trái',
    heading: 'Có trái, từ khoảng năm 5: một vòng mỗi năm',
    cards: [
      {
        title: '1. Sau thu hoạch',
        steps: ['Tỉa cành, bón vôi, phân chuồng', 'Bón NPK phục hồi 3 lần theo đợt lá'],
      },
      { title: '2. Tạo mầm hoa', steps: ['Bón phân tạo mầm, dọn gốc', 'Để khô 7 đến 14 ngày'] },
      {
        title: '3. Ra hoa',
        steps: [
          'Mắt cua dài khoảng 0,5 cm thì tưới lại, tăng dần',
          'Giữ một đợt hoa',
          'Thụ phấn buổi tối, 3 đến 5 đêm',
        ],
      },
      {
        title: '4. Nuôi trái',
        steps: ['Tỉa trái tuần 3, 4 và tuần 6 đến 8 sau khi hoa nở', 'Canh sâu đục trái, rệp sáp'],
      },
      {
        title: '5. Trước thu hoạch',
        steps: [
          'Bón kali trước 3 đến 4 tuần',
          'Ngừng phun thuốc ít nhất 15 ngày, nhãn ghi dài hơn thì theo nhãn',
        ],
      },
    ],
    fertilizer: [],
    sources: [cite(HANDBOOK, '21, 22, 26 đến 29'), cite(PEST_PROCESS_2021, '5, 6')],
  },
];
