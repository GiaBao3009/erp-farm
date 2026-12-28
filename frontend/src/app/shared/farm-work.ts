// Loại việc trên đồi, dùng chung cho nhật ký canh tác, việc khoán và chấm công nhân sự
export type FarmLogKind =
  'fertilizing' | 'spraying' | 'watering' | 'pruning' | 'mowing' | 'flower_treatment' | 'other';

// Thứ tự hiện trong ô chọn
export const FARM_LOG_KINDS: readonly FarmLogKind[] = [
  'fertilizing',
  'spraying',
  'watering',
  'pruning',
  'mowing',
  'flower_treatment',
  'other',
];

// Việc có dùng thuốc nên hỏi số ngày cách ly
export function usesPesticide(kind: string): boolean {
  return kind === 'spraying' || kind === 'flower_treatment';
}

export interface SupplyOption {
  id: string;
  name: string;
  category: 'fertilizer' | 'pesticide' | 'tool' | 'other';
  unit: string;
  quantity: string;
  quarantineDays: number | null;
}

// Vật tư đã dùng gửi lên máy chủ
export interface SuppliesUsed {
  supplies: { supplyId: string; quantity: string }[];
  quarantineDays: number | null;
}

// Máy chủ trả lời trước khi báo xong việc. `supplies` null là không phải hỏi, báo xong được luôn
export interface FinishQuestion {
  kind: FarmLogKind;
  supplies: SupplyOption[] | null;
}
