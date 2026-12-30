import { Treatment } from '~/shared/pest-library/library.type';

export interface Diagnosis {
  id: string;
  hillId: string | null;
  hillName: string | null;
  note: string;
  // Ảnh nhỏ, JPEG dạng base64
  thumbnail: string;
  createdByName: string;
  createdAt: string;
  isAsked: boolean;
  // AI nghi ngờ, giống nhất đứng đầu
  guesses: Guess[];
  // Số ảnh đã rõ bệnh của vườn gửi kèm lúc hỏi
  sampleCount: number;
  // Bệnh thật, trống là chưa biết
  disease: string;
  isUnsure: boolean;
  // Trống khi chưa có AI đoán hoặc chưa rõ bệnh thật
  isRight: boolean | null;
  verifiedByName: string | null;
  verifiedAt: string | null;
  // Kết quả xử lý, null là chưa ghi
  treatment: Treatment | null;
}

// Để chọn nhóm thuốc. Không được xem Kho, Nhật ký thì máy chủ trả về trống
export interface MedicineHints {
  // Mỗi loại thuốc còn hàng một dòng
  inStock: string[][];
  // Nhóm đã dùng ở lần phun trước của đồi này
  lastGroups: string[];
}

export interface Guess {
  disease: string;
  check: string;
}

export type DiagnosisState = 'waiting' | 'known';

export interface PestSummary {
  isEnabled: boolean;
  checkedCount: number;
  rightCount: number;
  waitingCount: number;
}

export interface DiagnosisPage {
  items: Diagnosis[];
  hasMore: boolean;
}

export interface PlotOption {
  id: string;
  name: string;
  hillName: string;
}

export interface DiagnosisInput {
  requestId: string;
  plotId: string | null;
  note: string;
  photo: string;
  thumbnail: string;
}
