import { LibraryEntry, LibraryPart, PhotoCredit } from './library.type';

// Nội dung Thư viện. Chữ lấy từ hai tài liệu dưới đây, muốn sửa thì mở đúng trang rồi sửa.
// Chỉ ghi nhóm thuốc IRAC, FRAC. Không ghi tên thuốc, không ghi liều (Hy chốt 28/12/2026).

// Bộ lọc của Thư viện
export const LIBRARY_PARTS: { part: LibraryPart; label: string }[] = [
  { part: 'leaf', label: 'Lá' },
  { part: 'trunk', label: 'Thân, cành' },
  { part: 'root', label: 'Rễ' },
  { part: 'fruit', label: 'Trái, hoa' },
  { part: 'insect', label: 'Sâu, rệp, nhện' },
];

// Tài liệu gốc của phần dấu hiệu, cách chữa
export const LIBRARY_SOURCES = [
  {
    label: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt',
    url: 'https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/STHDKT%20canh%20tac%20sau%20rieng.pdf',
  },
  {
    label: 'Quy trình của Cục Bảo vệ thực vật 2021',
    url: 'https://ppd.gov.vn/FileUpload/Documents/P.%20Ke%20hoach/TBKT/21.12.25_%20Quy%20tr%C3%ACnh%20QLSB%20sau%20rieng-revised%203.pdf',
  },
];

// Nguồn ảnh. Giấy phép CC BY 4.0 cho dùng lại với điều kiện ghi tên tác giả, nên không được bỏ dòng này
const VINH_LONG: PhotoCredit = {
  author: 'Tan Nguyen 2025, vườn ở Vĩnh Long, CC BY 4.0',
  url: 'https://data.mendeley.com/datasets/mhjwyb5p48',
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
    cure: {
      steps: [
        'Cạo sạch vỏ thối quanh vết chảy nhựa',
        'Làm rãnh cho thoát nước',
        'Tỉa cành cho gốc thoáng',
        'Bón phân hữu cơ hoai với nấm Trichoderma trước mùa mưa',
      ],
      when: 'Bôi lên chỗ đã cạo, chọn một trong các nhóm:',
      groups: ['FRAC P07', 'FRAC 4', 'FRAC 40'],
      again:
        'Bôi lại sau 5 đến 7 ngày tới khi vết khô. Hơn 30% số cây bị thì phải xử lý cả cây chưa bệnh, nên gọi kỹ sư.',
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
    cure: {
      steps: ['Xới nhẹ quanh gốc', 'Rải vôi quanh tán', 'Bón phân hữu cơ hoai với nấm Trichoderma'],
      when: 'Tưới quanh gốc, chọn một trong các nhóm:',
      groups: ['FRAC P07', 'FRAC 4', 'FRAC 40'],
      again: '',
    },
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
    ],
    signs: ['Lá đầu ngọn rụng sớm', 'Cành khô dần từ ngọn xuống', 'Cắt ra thấy vỏ và gỗ thâm đen'],
    source: 'quy trình của Cục Bảo vệ thực vật 2021, trang 2 đến 7',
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
      { url: '/library/rep-sap-1.jpg', caption: 'Lớp sáp trắng bám trên lá', credit: VINH_LONG },
    ],
    signs: ['Rệp trắng bám cuống và vỏ trái, nhiều ở chùm trái', 'Vỏ trái bị đen vì nấm bồ hóng'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 42, 43',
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
    advice: 'Hai tài liệu của Cục không có mục riêng cho bọ trĩ. Hỏi kỹ sư trước khi phun.',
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
    photos: [],
    signs: [
      'Lá non có chấm, nặng thì rụng hàng loạt',
      'Rầy tiết mật ngọt làm có bồ hóng',
      'Mạnh vào mùa nắng',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 41, 42',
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
    photos: [],
    signs: ['Lá có chấm trắng li ti, vàng như phủ bụi', 'Nặng thì lá bạc trắng, dễ rụng'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 43, 44',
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
    signs: ['Đường ăn ngoằn ngoèo dưới vỏ', 'Lỗ đục có phân sâu', 'Nhánh hoặc cả cây có thể chết'],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 44, 45',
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
    id: 'sau-duc-trai-hoa',
    name: 'Sâu đục trái, hoa',
    parts: ['insect', 'fruit'],
    photos: [],
    signs: [
      'Lỗ đục trên trái, có phân nâu đen',
      'Trái non méo rồi rụng, trái lớn dễ bị nấm vào',
      'Hoa bị ăn, hư và rụng',
    ],
    source: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt, trang 37 đến 39',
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
    id: 'la-khoe-de-so',
    name: 'Lá khỏe để so',
    parts: ['leaf'],
    photos: [
      { url: '/library/la-khoe-de-so-1.jpg', caption: 'Lá xanh đậm, nguyên vẹn', credit: LEAF_SET },
    ],
    signs: ['Lá xanh đậm, nguyên, không đốm'],
    source: 'mô tả của tác giả bộ ảnh',
    advice: 'Cây khỏe, không cần xử lý.',
  },
];
