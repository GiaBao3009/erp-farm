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

export interface FarmLog {
  id: string;
  kind: FarmLogKind;
  plotName: string;
  hillName: string;
  doneOn: string;
  // Ngày hết cách ly
  quarantineUntil: string | null;
  isQuarantined: boolean;
  note: string;
  supplies: { name: string; unit: string; quantity: string }[];
  createdByName: string;
  isCancelled: boolean;
}

export interface FarmLogPage {
  items: FarmLog[];
  hasMore: boolean;
}

export interface SupplyOption {
  id: string;
  name: string;
  category: 'fertilizer' | 'pesticide' | 'tool' | 'other';
  unit: string;
  quantity: string;
  quarantineDays: number | null;
}

export interface FarmLogOptions {
  plots: { id: string; name: string; hillName: string }[];
  supplies: SupplyOption[];
}

export interface FarmLogInput {
  requestId: string;
  kind: FarmLogKind;
  plotId: string;
  doneOn: string;
  quarantineDays: number | null;
  note: string;
  supplies: { supplyId: string; quantity: string }[];
}
