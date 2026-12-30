import { LibraryEntry, LibraryPart, PhotoCredit } from './library.type';
import {
  HANDBOOK,
  PROCESS_2025,
  FARMER_GUIDE,
  PEST_PROCESS_2021,
  ACIAR,
  HUSK_BORER,
  cite,
} from './sources';

// Nội dung Thư viện, dùng chung cho Thư viện và Cách xử lý ở Sâu bệnh. Muốn sửa thì mở đúng trang tài liệu rồi sửa.
// Chỉ ghi nhóm thuốc IRAC, FRAC. Không ghi tên thuốc, không ghi liều (Hy chốt 28/12/2026).
// Ảnh chỉ của cây sầu riêng, không có thì để trống (Hy chốt 30/12/2026).

// Bộ lọc của Thư viện
export const LIBRARY_PARTS: { part: LibraryPart; label: string }[] = [
  { part: 'leaf', label: 'Lá' },
  { part: 'trunk', label: 'Thân, cành' },
  { part: 'root', label: 'Rễ' },
  { part: 'fruit', label: 'Trái, hoa' },
  { part: 'insect', label: 'Sâu, rệp, nhện' },
];

// Nguồn ảnh. Giấy phép CC BY, CC BY-SA, CC BY-NC (không dùng để bán) cho dùng lại với điều kiện ghi tên tác giả, nên không được bỏ dòng này
const VINH_LONG: PhotoCredit = {
  author: 'Tan Nguyen 2025, vườn ở Vĩnh Long, CC BY-NC 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12670932/',
};
const LEAF_SET: PhotoCredit = {
  author: 'Truong Nguyen Thanh và cộng sự 2025, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12272783/',
};
const ROOT_STUDY: PhotoCredit = {
  author: 'Xing và cộng sự 2026, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC13609522/',
};
const DIEBACK_STUDY: PhotoCredit = {
  author: 'Pongpisutta và cộng sự 2023, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC10490359/',
};
const CANKER_STUDY: PhotoCredit = {
  author: 'Scanu và cộng sự 2021, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC8539753/',
};
const PSYLLID_STUDY: PhotoCredit = {
  author: 'Tang và cộng sự 2025, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12430213/',
};
const MITE_STUDY: PhotoCredit = {
  author: 'Tang và cộng sự 2025, CC BY 4.0, đã xóa khung đánh dấu',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12430213/',
};
const MEALYBUG_STUDY: PhotoCredit = {
  author: 'Chiu và cộng sự 2025, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12393072/',
};
const FUSARIUM_STUDY: PhotoCredit = {
  author: 'Jiang và cộng sự 2026, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC13516780/',
};
const FLOWER_STUDY: PhotoCredit = {
  author: 'Potijun và cộng sự 2025, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC12275947/',
};
const FRUIT_STUDY: PhotoCredit = {
  author: 'Husin và cộng sự 2018, CC BY',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC6137565/',
};
const SEEDLING_STUDY: PhotoCredit = {
  author: 'Thongkamngam và cộng sự 2026, CC BY 4.0',
  url: 'https://pmc.ncbi.nlm.nih.gov/articles/PMC13766065/',
};
const SEED_BORER_STUDY: PhotoCredit = {
  author: 'Chamsuk và cộng sự 2026, Thái Lan, CC BY 4.0, cắt từ hình gốc',
  url: 'https://doi.org/10.3390/d18050284',
};

export const LIBRARY: LibraryEntry[] = [
  {
    id: 'nut-than-xi-mu',
    name: 'Nứt thân xì mủ',
    parts: ['trunk'],
    photos: [
      {
        url: '/library/nut-than-xi-mu-1.jpg',
        caption: 'Vỏ nứt, chảy nhựa nâu đỏ',
        credit: VINH_LONG,
      },
      {
        url: '/library/nut-than-xi-mu-2.jpg',
        caption: 'Vỏ thân bị loét, ảnh chụp ở Việt Nam',
        credit: CANKER_STUDY,
      },
    ],
    signs: [
      'Thân có vùng ướt, đổi màu, chảy nhựa nâu',
      'Cạo vỏ thấy bên trong nâu đen',
      'Lá vàng, cây không lớn rồi chết dần',
    ],
    source:
      'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 46, 47 và quy trình của Cục Bảo vệ thực vật 2021',
    prevention: {
      steps: [
        'Cuối mùa khô quét vôi lên gốc, cao từ 0,5 đến 1,2 m',
        'Không để nước đọng quanh gốc',
        'Cây có trái thì giữ cành thấp nhất cách đất ít nhất 1 m',
        'Bón phân cân đối, tránh dư đạm',
      ],
      sources: [cite(PROCESS_2025, '13, 14'), cite(FARMER_GUIDE, '47')],
    },
    cure: {
      steps: [
        'Cạo sạch vỏ thối quanh vết chảy nhựa',
        'Làm rãnh cho thoát nước',
        'Tỉa cành cho gốc thoáng',
        'Bón phân hữu cơ hoai với nấm Trichoderma trước mùa mưa',
      ],
      when: 'Bôi lên chỗ đã cạo, chọn một trong các nhóm:',
      groups: ['FRAC P07', 'FRAC 4 + M03', 'FRAC 40'],
      again:
        'Bôi lại sau 5 đến 7 ngày tới khi vết khô. Hơn 30% số cây bị thì phải tiêm thân cho cả cây chưa bệnh, chỉ tiêm cây có thân từ 15 cm, nên gọi kỹ sư.',
    },
  },
  {
    id: 'thoi-re',
    name: 'Thối rễ',
    parts: ['root'],
    photos: [
      {
        url: '/library/thoi-re-1.jpg',
        caption: 'Rễ cây bệnh đào lên, rễ nhỏ hư nhiều',
        credit: ROOT_STUDY,
      },
      {
        url: '/library/thoi-re-2.jpg',
        caption: 'Cắt ra thấy vỏ rễ mục, gỗ nâu',
        credit: ROOT_STUDY,
      },
      { url: '/library/thoi-re-3.jpg', caption: 'Gốc cây bệnh, vỏ đã cạo', credit: ROOT_STUDY },
      {
        url: '/library/thoi-re-4.jpg',
        caption: 'Nhìn trên cây: lá vàng, tán thưa',
        credit: ROOT_STUDY,
      },
    ],
    signs: ['Rễ nhánh và chóp rễ bị hư', 'Cành non chết dần, cành héo', 'Cây kiệt sức rồi chết'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 51',
    prevention: {
      steps: [
        'Không để nước đọng quanh gốc',
        'Phủ gốc bằng rơm hoặc cỏ khô, dày 10 đến 20 cm',
        'Không tưới tràn trên đất trống',
      ],
      sources: [cite(PROCESS_2025, '6, 13'), cite(ACIAR, '163')],
    },
    cure: {
      steps: ['Xới nhẹ quanh gốc', 'Rải vôi quanh tán', 'Bón phân hữu cơ hoai với nấm Trichoderma'],
      when: 'Tưới quanh gốc, chọn một trong các nhóm:',
      groups: ['FRAC P07', 'FRAC 4', 'FRAC 40'],
      again: '',
    },
  },
  {
    id: 'thoi-than-do-nam-fusarium',
    name: 'Thối thân do nấm Fusarium',
    parts: ['trunk'],
    photos: [
      {
        url: '/library/thoi-than-do-nam-fusarium-1.jpg',
        caption: 'Cạo vỏ ở nách cành thấy gỗ thâm nâu đen',
        credit: FUSARIUM_STUDY,
      },
      {
        url: '/library/thoi-than-do-nam-fusarium-2.jpg',
        caption: 'Vết bệnh ở chỗ cành nối thân',
        credit: FUSARIUM_STUDY,
      },
      {
        url: '/library/thoi-than-do-nam-fusarium-3.jpg',
        caption: 'Cây bệnh rụng lá, khô ngọn',
        credit: FUSARIUM_STUDY,
      },
    ],
    signs: [
      'Vết sần sùi xám trắng tới nâu nhạt ở chỗ cành nối thân',
      'Có thể chảy nhựa đặc màu vàng nâu',
      'Cạo vỏ thấy bên trong nâu đến đen',
      'Lá thưa, rụng nhiều, cây yếu dần',
    ],
    source: 'nghiên cứu của Jiang và cộng sự 2026',
    advice:
      'Dễ nhầm với Nứt thân xì mủ. Hai tài liệu của Cục không có mục này, nên hỏi kỹ sư trước khi dùng thuốc.',
  },
  {
    id: 'thoi-goc-cay-con-do-nam-hach',
    name: 'Thối gốc cây con do nấm hạch',
    parts: ['root', 'trunk'],
    photos: [
      {
        url: '/library/thoi-goc-cay-con-do-nam-hach-1.jpg',
        caption: 'Cây con héo khô, rụng gần hết lá',
        credit: SEEDLING_STUDY,
      },
      {
        url: '/library/thoi-goc-cay-con-do-nam-hach-2.jpg',
        caption: 'Gốc và rễ thâm đen',
        credit: SEEDLING_STUDY,
      },
      {
        url: '/library/thoi-goc-cay-con-do-nam-hach-3.jpg',
        caption: 'Hạt nấm tròn, trắng vàng, có tơ trắng',
        credit: SEEDLING_STUDY,
      },
    ],
    signs: [
      'Cây con héo rồi khô',
      'Gốc và rễ thâm đen',
      'Quanh gốc có tơ trắng, hạt nhỏ tròn trắng đến nâu',
    ],
    source: 'nghiên cứu của Thongkamngam và cộng sự 2026',
    advice:
      'Hai tài liệu của Cục không có mục này cho cây con, nên hỏi kỹ sư trước khi dùng thuốc.',
  },
  {
    id: 'kho-canh-heo-ngon',
    name: 'Khô cành, héo ngọn',
    parts: ['trunk'],
    photos: [
      {
        url: '/library/kho-canh-heo-ngon-1.jpg',
        caption: 'Cây 5 năm khô từ ngọn xuống',
        credit: DIEBACK_STUDY,
      },
      {
        url: '/library/kho-canh-heo-ngon-2.jpg',
        caption: 'Cắt cành thấy gỗ thâm nâu đen',
        credit: DIEBACK_STUDY,
      },
      {
        url: '/library/kho-canh-heo-ngon-3.jpg',
        caption: 'Đốm nấm trắng trên cành bệnh',
        credit: DIEBACK_STUDY,
      },
      {
        url: '/library/kho-canh-heo-ngon-4.jpg',
        caption: 'Lá vàng ở đầu cành',
        credit: DIEBACK_STUDY,
      },
    ],
    signs: ['Lá đầu ngọn rụng sớm', 'Cành khô dần từ ngọn xuống', 'Cắt ra thấy vỏ và gỗ thâm đen'],
    source: 'quy trình của Cục Bảo vệ thực vật 2021, trang 2 đến 7',
    prevention: {
      steps: [
        'Tỉa cành sau thu hoạch, lúc trời nắng',
        'Trước mùa mưa đào hố gom lá rụng, cành khô',
        'Cuối mùa mưa phun nấm, vi khuẩn có lợi như Trichoderma, Bacillus, vào chiều mát',
      ],
      sources: [cite(PEST_PROCESS_2021, '2, 3')],
    },
    cure: {
      steps: [
        'Cắt cành khô, gom đem tiêu hủy',
        'Tỉa cành vào khoảng tháng 9, tháng 10',
        'Làm cỏ, cho thoát nước tốt',
      ],
      when: 'Phun khi từ 5% số cây bị trở lên, chọn một trong các nhóm:',
      groups: ['FRAC 3', 'FRAC 40 + M03'],
      again: 'Cây bị nặng thì phun 2 lần, cách nhau 7 đến 10 ngày.',
    },
  },
  {
    id: 'than-thu',
    name: 'Thán thư',
    parts: ['leaf'],
    photos: [
      {
        url: '/library/than-thu-1.jpg',
        caption: 'Cháy từ chóp và mép, có vòng lồng nhau',
        credit: LEAF_SET,
      },
      { url: '/library/than-thu-2.jpg', caption: 'Mép lá khô trắng, viền nâu', credit: VINH_LONG },
    ],
    signs: [
      'Vết nâu lan từ mép hoặc chóp lá vào',
      'Vết cũ có vòng đen lồng nhau',
      'Hay gặp ở cây yếu, mùa nắng, sau thu hoạch',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 48',
    prevention: {
      steps: [
        'Giữ đất đủ ẩm, không để cây khô hạn',
        'Bón phân cân đối',
        'Tỉa cành sau thu hoạch cho vườn thoáng',
      ],
      sources: [cite(PROCESS_2025, '8, 14')],
    },
    cure: {
      steps: ['Tỉa cành bệnh nặng, gom đem tiêu hủy', 'Tỉa cho vườn thoáng', 'Tưới và bón phân đủ'],
      when: 'Phun khi bệnh vừa xuất hiện, chọn một trong các nhóm:',
      groups: ['FRAC M03', 'FRAC P07'],
      again: '',
    },
  },
  {
    id: 'chay-la',
    name: 'Cháy lá',
    parts: ['leaf'],
    photos: [
      {
        url: '/library/chay-la-1.jpg',
        caption: 'Lá khô, dính vào nhau trên cành',
        credit: LEAF_SET,
      },
    ],
    signs: [
      'Đốm nâu sũng nước lan dọc mép lá',
      'Lá co dúm, khô rồi rụng',
      'Các lá dính nhau bởi tơ nấm, mạnh vào mùa mưa',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 48, 49',
    prevention: {
      steps: [
        'Vườn ươm đặt cây thưa',
        'Không đặt cây con dưới tán cây lớn',
        'Dọn lá, cành bệnh rụng dưới gốc',
      ],
      sources: [cite(FARMER_GUIDE, '49')],
    },
    cure: {
      steps: ['Cắt cành lá bệnh, gom đem tiêu hủy', 'Tỉa tán cho thoáng', 'Không tưới thừa nước'],
      when: 'Tài liệu không ghi lúc nào nên phun, hỏi kỹ sư trước. Các nhóm có nêu:',
      groups: ['FRAC U18', 'FRAC 3'],
      again: '',
    },
  },
  {
    id: 'dom-la-phomopsis',
    name: 'Đốm lá Phomopsis',
    parts: ['leaf'],
    photos: [
      {
        url: '/library/dom-la-phomopsis-1.jpg',
        caption: 'Đốm nhỏ có quầng vàng',
        credit: LEAF_SET,
      },
    ],
    signs: ['Đốm nhỏ như đầu kim, có quầng vàng', 'Nặng thì đốm giống mắt cua, lan vào trong'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 49',
    cure: {
      steps: ['Nhổ bỏ cây bệnh, dọn sạch lá cành bệnh'],
      when: 'Nhóm có nêu trong tài liệu:',
      groups: ['FRAC M03'],
      again: '',
    },
  },
  {
    id: 'dom-rong',
    name: 'Đốm rong',
    parts: ['leaf'],
    photos: [
      {
        url: '/library/dom-rong-1.jpg',
        caption: 'Đốm tròn màu gạch trên mặt lá',
        credit: LEAF_SET,
      },
    ],
    signs: [
      'Đốm tròn màu gạch, rộng 0,2 đến 1 cm, hơi nhô lên',
      'Mặt trên lá có sợi tơ',
      'Trên cành non làm cành bị nứt',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 49, 50',
    prevention: {
      steps: ['Trồng thưa, tỉa tán vừa phải cho có nắng'],
      sources: [cite(FARMER_GUIDE, '50')],
    },
    cure: {
      steps: ['Cắt cành bệnh, gom đem tiêu hủy', 'Tỉa tán cho thoáng'],
      when: 'Phun khi bệnh vừa xuất hiện:',
      groups: ['FRAC M01'],
      again: '',
    },
  },
  {
    id: 'thoi-trai',
    name: 'Thối trái',
    parts: ['fruit'],
    photos: [
      {
        url: '/library/thoi-trai-1.jpg',
        caption: 'Vùng thối thâm đen ở đuôi trái',
        credit: VINH_LONG,
      },
    ],
    signs: [
      'Chấm nâu đen quanh trái, lan xuống từ cuống',
      'Vết lõm, thịt nhũn, có mùi chua',
      'Trời ẩm có thể thấy tơ nấm trắng',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 50, 51',
    prevention: {
      steps: [
        'Tỉa bỏ trái méo, trái bệnh, chùm quá dày',
        'Nhặt trái rụng, trái thối đem ra khỏi vườn',
      ],
      sources: [cite(PROCESS_2025, '12'), cite(ACIAR, '165, 166')],
    },
    cure: {
      steps: ['Tránh làm trầy trái', 'Không để trái chạm đất, chạm cỏ khi thu hoạch'],
      when: 'Phun ngừa, chọn một trong các nhóm:',
      groups: ['FRAC P07', 'FRAC 4', 'FRAC 40'],
      again: '',
    },
  },
  {
    id: 'rep-sap',
    name: 'Rệp sáp',
    parts: ['insect', 'fruit'],
    photos: [
      {
        url: '/library/rep-sap-1.jpg',
        caption: 'Rệp bám kín vỏ trái, vỏ bị đen',
        credit: MEALYBUG_STUDY,
      },
      {
        url: '/library/rep-sap-2.jpg',
        caption: 'Một con rệp sáp phóng to',
        credit: MEALYBUG_STUDY,
      },
      { url: '/library/rep-sap-3.jpg', caption: 'Lớp sáp trắng bám trên lá', credit: VINH_LONG },
    ],
    signs: ['Rệp trắng bám cuống và vỏ trái, nhiều ở chùm trái', 'Vỏ trái bị đen vì nấm bồ hóng'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 42, 43',
    prevention: {
      steps: ['Đặt bả diệt kiến dưới đất và ở chạc cành', 'Tỉa bớt chùm hoa quá dày'],
      sources: [cite(PROCESS_2025, '15'), cite(PEST_PROCESS_2021, '2, 3')],
    },
    cure: {
      steps: [
        'Phun nước rửa rệp trên trái',
        'Tỉa trái non bị nặng',
        'Không trồng xen mãng cầu, chôm chôm',
        'Giữ bọ rùa',
      ],
      when: 'Phun khi rệp nhiều, chọn một trong các nhóm, hoặc dầu khoáng:',
      groups: ['IRAC 16', 'IRAC 23', 'IRAC 4A'],
      again: '',
    },
  },
  {
    id: 'bo-tri',
    name: 'Bọ trĩ',
    parts: ['insect', 'fruit'],
    photos: [
      {
        url: '/library/bo-tri-1.jpg',
        caption: 'Bọ nhỏ màu đen bám trên nụ hoa',
        credit: VINH_LONG,
      },
    ],
    signs: [
      'Côn trùng rất nhỏ trên lá, hoa, trái non',
      'Lá xoăn, có vệt bạc',
      'Đậu trái kém, trái méo',
    ],
    source: 'mô tả của tác giả bộ ảnh',
    prevention: {
      steps: ['Dùng nấm có lợi như nấm xanh, nấm trắng', 'Giữ thiên địch, hạn chế thuốc hóa học'],
      sources: [cite(PROCESS_2025, '16')],
    },
    advice: 'Hỏi kỹ sư trước khi phun.',
  },
  {
    id: 'nam-bo-hong',
    name: 'Nấm bồ hóng',
    parts: ['fruit', 'leaf'],
    photos: [
      {
        url: '/library/nam-bo-hong-1.jpg',
        caption: 'Lớp đen bám trên cành, cuống trái',
        credit: VINH_LONG,
      },
    ],
    signs: ['Lớp bột đen trên lá, vỏ trái', 'Mọc trên mật ngọt do rầy, rệp tiết ra'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 41 và 43',
    prevention: {
      steps: ['Phòng rầy và rệp sớm, vì nấm sống trên mật chúng tiết ra'],
      sources: [cite(HANDBOOK, '41, 43')],
    },
    advice: 'Muốn hết bồ hóng thì phải trị rầy hoặc rệp trước. Xem mục Rệp sáp, Rầy nhảy.',
  },
  {
    id: 'vang-la',
    name: 'Vàng lá',
    parts: ['leaf', 'root'],
    photos: [{ url: '/library/vang-la-1.jpg', caption: 'Lá vàng cả cành', credit: VINH_LONG }],
    signs: ['Vàng lá chỉ là dấu hiệu, chưa phải tên bệnh', 'Có thể do rễ non thối nâu đen'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 46',
    advice:
      'Xem gốc có chảy nhựa không, bới xem rễ non có thối nâu đen không. Có thì xem mục Nứt thân xì mủ, Thối rễ. Không có thì hỏi kỹ sư.',
  },
  {
    id: 'ray-nhay',
    name: 'Rầy nhảy',
    parts: ['insect', 'leaf'],
    photos: [
      {
        url: '/library/ray-nhay-1.jpg',
        caption: 'Rầy non có tua sáp trắng, bám trên lá sầu riêng',
        credit: PSYLLID_STUDY,
      },
    ],
    signs: [
      'Lá non có chấm, nặng thì rụng hàng loạt',
      'Rầy tiết mật ngọt làm có bồ hóng',
      'Mạnh vào mùa nắng',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 41, 42',
    prevention: {
      steps: [
        'Giữ bọ rùa, kiến vàng, nhện ăn mồi, ong ký sinh',
        'Hạn chế thuốc hóa học để thiên địch còn sống',
      ],
      sources: [cite(PROCESS_2025, '16'), cite(PEST_PROCESS_2021, '4')],
    },
    cure: {
      steps: ['Cho cây ra đọt cùng một đợt', 'Giữ vườn thoáng', 'Giữ ong ký sinh và bọ rùa'],
      when: 'Phun lúc cây vừa nhú đọt, chọn một trong các nhóm:',
      groups: ['IRAC 4A', 'IRAC 6', 'IRAC 16', 'IRAC 23'],
      again: '',
    },
  },
  {
    id: 'nhen-do',
    name: 'Nhện đỏ',
    parts: ['insect', 'leaf'],
    photos: [
      { url: '/library/nhen-do-1.jpg', caption: 'Nhện đỏ trên lá sầu riêng', credit: MITE_STUDY },
    ],
    signs: ['Lá có chấm trắng li ti, vàng như phủ bụi', 'Nặng thì lá bạc trắng, dễ rụng'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 43, 44',
    prevention: {
      steps: ['Giữ bọ rùa, kiến vàng, nhện ăn mồi, ong ký sinh', 'Có thể dùng nấm xanh, nấm trắng'],
      sources: [cite(PROCESS_2025, '16')],
    },
    cure: {
      steps: ['Giữ nhện ăn mồi và thiên địch'],
      when: 'Phun khi nhện nhiều, chọn một trong các nhóm, hoặc dầu khoáng:',
      groups: ['IRAC 6', 'IRAC 4A', 'FRAC M02'],
      again: '',
    },
  },
  {
    id: 'sau-duc-than',
    name: 'Sâu đục thân',
    parts: ['insect', 'trunk'],
    photos: [],
    reference: { pages: 'Hình 41, 42, trang 44, 45', url: `${HANDBOOK.url}#page=45` },
    signs: [
      'Lỗ đục có phân nâu đậm đùn ra',
      'Đường ăn ngoằn ngoèo dưới vỏ',
      'Sâu non vàng nhạt, không chân, miệng đen',
      'Con lớn là xén tóc dài 4 đến 5 cm, râu dài hơn thân, cánh có chấm đỏ',
      'Nhánh hoặc cả cây có thể chết',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 44, 45',
    prevention: {
      steps: [
        'Giữ vườn thoáng',
        'Cắt bỏ cành bị sâu, đem tiêu hủy',
        'Bắt con xén tóc bằng bả chua ngọt',
      ],
      sources: [cite(HUSK_BORER)],
    },
    cure: {
      steps: [
        'Khoét lỗ đục để bắt sâu',
        'Đặt bẫy đèn vào đầu mùa mưa',
        'Đi thăm vườn thường xuyên',
      ],
      when: 'Tài liệu không nêu thuốc cho sâu này. Bắt tay không hết thì hỏi kỹ sư.',
      groups: [],
      again: '',
    },
  },
  {
    id: 'mot-duc-than-canh',
    name: 'Mọt đục thân, cành',
    parts: ['insect', 'trunk'],
    photos: [
      {
        url: '/library/mot-duc-than-canh-1.jpg',
        caption: 'Mùn cưa đùn ra ở chỗ mọt đục',
        credit: DIEBACK_STUDY,
      },
      {
        url: '/library/mot-duc-than-canh-2.jpg',
        caption: 'Con mọt phóng to, thật ra rất nhỏ',
        credit: DIEBACK_STUDY,
      },
    ],
    signs: [
      'Mùn cưa đùn ra từ lỗ nhỏ trên thân, cành',
      'Hay gặp ở gốc, thân, cành chính dưới tán',
      'Thường vào chỗ cây đã bệnh hoặc yếu',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 45, 46',
    cure: {
      steps: ['Đi thăm vườn thường xuyên để thấy sớm'],
      when: 'Phun khi thấy mọt, nhóm trị mọt đi kèm một nhóm trị nấm:',
      groups: ['IRAC 6 + FRAC 40', 'IRAC 6 + FRAC P07'],
      again: '',
    },
  },
  {
    id: 'sau-duc-trai-hoa',
    name: 'Sâu đục trái, hoa',
    parts: ['insect', 'fruit'],
    photos: [],
    reference: { pages: 'Hình 23 đến 26, trang 37 đến 39', url: `${HANDBOOK.url}#page=38` },
    signs: [
      'Lỗ đục trên trái, có phân nâu đen',
      'Sâu non trắng, lớn lên hơi hồng, dài hơn 1 cm',
      'Bướm nhỏ màu vàng, cánh có nhiều chấm đen',
      'Trái non méo rồi rụng, trái lớn dễ bị nấm vào',
      'Hoa bị ăn, hư và rụng, cuống hoa có phân nâu đen',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 37 đến 39',
    prevention: {
      steps: [
        'Đi thăm vườn thường xuyên lúc ra hoa, nuôi trái',
        'Giữ kiến sư tử, bọ ngựa, nhện ăn mồi',
      ],
      sources: [cite(PROCESS_2025, '15, 16')],
    },
    cure: {
      steps: [
        'Gom chùm hoa, trái bị sâu đem tiêu hủy',
        'Tỉa trái kém phát triển',
        'Chêm đoạn gỗ nhỏ giữa các trái cho khỏi chạm nhau',
      ],
      when: 'Phun khi cần, lúc ra hoa và nuôi trái, chọn một trong các nhóm:',
      groups: ['IRAC 11A', 'IRAC 5', 'IRAC 28', 'IRAC 7C'],
      again: '',
    },
  },
  {
    id: 'sau-duc-hat',
    name: 'Sâu đục hạt',
    parts: ['insect', 'fruit'],
    photos: [
      {
        url: '/library/sau-duc-hat-1.jpg',
        caption: 'Sâu đục hạt nằm trong trái sầu riêng',
        credit: {
          author: 'Monarchatto, CC BY-SA 4.0',
          url: 'https://commons.wikimedia.org/wiki/File:Durian_seed_borer_on_durian_flesh_and_seed.jpg',
        },
      },
      {
        url: '/library/sau-duc-hat-2.jpg',
        caption: 'Cơm sầu riêng bị sâu đục, có phân sâu',
        credit: {
          author: 'Monarchatto, CC BY-SA 4.0',
          url: 'https://commons.wikimedia.org/wiki/File:Larva_of_Mudaria_luteileprosa_boring_into_durian_seed.jpg',
        },
      },
      {
        url: '/library/sau-duc-hat-3.jpg',
        caption: 'Lỗ sâu chui ra trên vỏ trái, có phân đùn',
        credit: SEED_BORER_STUDY,
      },
      {
        url: '/library/sau-duc-hat-4.jpg',
        caption: 'Đường sâu ăn màu nâu bên trong vỏ',
        credit: SEED_BORER_STUDY,
      },
      {
        url: '/library/sau-duc-hat-5.jpg',
        caption: 'Sâu màu hồng, đầu đen',
        credit: SEED_BORER_STUDY,
      },
      {
        url: '/library/sau-duc-hat-6.jpg',
        caption: 'Con bướm nâu đen, cánh có đốm trắng vàng',
        credit: SEED_BORER_STUDY,
      },
    ],
    signs: [
      'Sâu màu hồng tới đỏ tím, đầu đen, dài 4 đến 5 cm',
      'Lúc đầu nhìn ngoài trái vẫn lành, về sau có lỗ tròn, có khi đùn phân ướt',
      'Cơm và hạt bị ăn, có phân sâu',
    ],
    source: 'nghiên cứu của Chamsuk và cộng sự 2026',
    advice: 'Chưa xác nhận sâu này có ở Tây Nguyên. Gặp trái giống ảnh thì chụp lại và hỏi kỹ sư.',
  },
  {
    id: 'la-khoe-de-so',
    name: 'Lá khỏe để so',
    parts: ['leaf'],
    isHealthy: true,
    photos: [
      { url: '/library/la-khoe-de-so-1.jpg', caption: 'Lá xanh đậm, nguyên vẹn', credit: LEAF_SET },
    ],
    signs: ['Lá xanh đậm, nguyên, không đốm'],
    source: 'mô tả của tác giả bộ ảnh',
    advice: 'Cây khỏe, không cần xử lý.',
  },
  {
    id: 'hoa-khoe-de-so',
    name: 'Hoa khỏe để so',
    parts: ['fruit'],
    isHealthy: true,
    photos: [
      {
        url: '/library/hoa-khoe-de-so-1.jpg',
        caption: 'Chùm nụ sáng màu, dày, không vết đen',
        credit: FLOWER_STUDY,
      },
    ],
    signs: ['Nụ vàng xanh, đều, cuống chắc'],
    source: 'ảnh trong bài của Potijun và cộng sự 2025',
    advice: 'Hoa khỏe, không cần xử lý.',
  },
  {
    id: 'trai-khoe-de-so',
    name: 'Trái khỏe để so',
    parts: ['fruit'],
    isHealthy: true,
    photos: [
      {
        url: '/library/trai-khoe-de-so-1.jpg',
        caption: 'Vỏ xanh, gai đều, không vết thâm',
        credit: FRUIT_STUDY,
      },
    ],
    signs: ['Vỏ xanh đều, gai nguyên, không chảy nhựa'],
    source: 'ảnh trong bài của Husin và cộng sự 2018',
    advice: 'Trái khỏe, không cần xử lý.',
  },
];
