import { SourceLink } from './library.type';

// Tài liệu của phần dấu hiệu, cách chữa, cách phòng, chăm sóc. Mỗi chỗ dùng ghi kèm số trang
export const HANDBOOK: SourceLink = {
  label: 'Sổ tay canh tác sầu riêng, Cục Trồng trọt',
  url: 'https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/STHDKT%20canh%20tac%20sau%20rieng.pdf',
};
export const PROCESS_2025: SourceLink = {
  label: 'Quy trình canh tác sầu riêng bền vững, số 1899, Cục Trồng trọt và Bảo vệ thực vật 2025',
  url: 'http://khuyennongtphcm.vn/wp-content/uploads/2025/07/30.6.2025-Quy-tr%C3%ACnh-s%E1%BA%A7u-ri%C3%AAng-Final-IN.pdf',
};
export const FARMER_GUIDE: SourceLink = {
  label: 'Hướng dẫn canh tác sầu riêng cho nông dân, Cục Trồng trọt và GIZ',
  url: 'http://wasi.org.vn/wp-content/uploads/2025/11/7.-So-tay-ToF_cay-sau-rieng_VietGAP.pdf',
};
export const PEST_PROCESS_2021: SourceLink = {
  label: 'Quy trình quản lý sâu bệnh sầu riêng, Cục Bảo vệ thực vật 2021',
  url: 'https://ppd.gov.vn/FileUpload/Documents/P.%20Ke%20hoach/TBKT/21.12.25_%20Quy%20tr%C3%ACnh%20QLSB%20sau%20rieng-revised%203.pdf',
};
export const ACIAR: SourceLink = {
  label: 'Quản lý nấm Phytophthora ở Đông Nam Á, ACIAR (Úc)',
  url: 'https://www.aciar.gov.au/sites/default/files/legacy/node/598/mn114-part3.pdf',
};
export const FLOOD_RECOVERY: SourceLink = {
  label: 'Phục hồi sầu riêng sau mưa lũ, Trung tâm Khuyến nông Lâm Đồng, 11/2025',
  url: 'https://khuyennong.lamdong.gov.vn/UpLoaded/files/2025/Th%C3%A1ng%2011/K%E1%BB%B9%20thu%E1%BA%ADt%20ph%E1%BB%A5c%20h%E1%BB%93i%20v%C3%A0%20ch%C4%83m%20s%C3%B3c%20c%C3%A2y%20S%E1%BA%A7u%20ri%C3%AAng%20sau%20m%C6%B0a%20l%C5%A9%20ngay%2024-11-2025.pdf',
};
export const HUSK_BORER: SourceLink = {
  label: 'Bài Sâu đục vỏ sầu riêng, Cục Bảo vệ thực vật 2014',
  url: 'https://www.ppd.gov.vn/canh-bao-svgh/bung-phat-sau-duc-vo-sau-rieng.html',
};
export const VIETGAP: SourceLink = {
  label: 'Sổ tay canh tác sầu riêng theo VietGAP, Cục Trồng trọt',
  url: 'https://daklakafiqad.gov.vn/Uploads/Content/2025/T4/huong%20dan%20ky%20thuat%20canh%20tac%20sau%20rieng.pdf',
};

// Dẫn nguồn kèm số trang
export function cite(source: SourceLink, pages?: string): SourceLink {
  return pages ? { ...source, label: `${source.label}, trang ${pages}` } : source;
}
