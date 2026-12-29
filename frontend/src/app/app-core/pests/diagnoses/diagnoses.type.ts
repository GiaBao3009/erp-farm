export interface Diagnosis {
  id: string;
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
