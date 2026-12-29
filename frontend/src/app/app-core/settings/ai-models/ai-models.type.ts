// Loại việc AI làm, mỗi loại chọn một model
export type AiTask = 'voice' | 'bill' | 'label' | 'advice' | 'pest';

export interface AiSettings {
  // Máy chủ đã có khóa Gemini
  isEnabled: boolean;
  models: { task: AiTask; model: string }[];
  // Các model khóa này gọi được, trống khi chưa có khóa hoặc không hỏi được Google
  available: string[];
}
