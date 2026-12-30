export type LibraryPart = 'leaf' | 'trunk' | 'root' | 'fruit' | 'insect';

export interface PhotoCredit {
  author: string;
  url: string;
}

export interface LibraryPhoto {
  url: string;
  caption: string;
  credit: PhotoCredit;
}

// Cách chữa có trong tài liệu
export interface LibraryCure {
  steps: string[];
  when: string;
  groups: string[];
  // Khi nào làm lại, trống nếu tài liệu không nêu
  again: string;
}

// Tài liệu gốc, mở ở thẻ mới
export interface SourceLink {
  label: string;
  url: string;
}

export interface LibraryEntry {
  id: string;
  name: string;
  parts: LibraryPart[];
  // Lá, hoa, trái khỏe để so, không phải bệnh
  isHealthy?: boolean;
  photos: LibraryPhoto[];
  // Chưa có ảnh được phép dùng thì dẫn tới trang có hình trong tài liệu
  reference?: { pages: string; url: string };
  signs: string[];
  source: string;
  // Cách phòng riêng, trống là tài liệu không nêu
  prevention?: { steps: string[]; sources: SourceLink[] };
  cure?: LibraryCure;
  // Lời dặn khi tài liệu không có cách chữa riêng
  advice?: string;
}

export type Outcome = 'cured' | 'better' | 'not_better';

// Kết quả xử lý một lần bị bệnh
export interface Treatment {
  outcome: Outcome;
  steps: string[];
  note: string;
  // 'none' là không dùng thuốc, 'other' là nhóm khác, còn lại là mã IRAC, FRAC
  group: string;
}

// Một lần vườn xử lý mà khỏi hoặc có đỡ
export interface PestSuccess {
  id: string;
  hillName: string | null;
  // Dấu hiệu ghi lúc chụp
  sign: string;
  // Ảnh nhỏ, JPEG dạng base64
  thumbnail: string;
  createdAt: string;
  disease: string;
  treatment: Treatment;
}
