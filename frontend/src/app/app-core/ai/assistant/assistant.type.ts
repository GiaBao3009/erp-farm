import { FarmLogKind } from '~/shared/farm-work';

// Trùng nhóm vật tư của Kho
export type SupplyCategory = 'fertilizer' | 'pesticide' | 'tool' | 'other';

export const SUPPLY_CATEGORIES: readonly SupplyCategory[] = [
  'fertilizer',
  'pesticide',
  'tool',
  'other',
];

export interface SupplyOption {
  id: string;
  name: string;
  unit: string;
}

export interface AssistantOptions {
  // Máy chủ đã có khóa Gemini
  isEnabled: boolean;
  supplies: SupplyOption[];
}

export interface AskInput {
  text: string;
  // WAV dạng base64
  audio: string | null;
  // JPEG dạng base64
  photo: string | null;
}

// Ô nào AI không chắc thì trống
export interface TaskAnswer {
  kind: 'task';
  heard: string;
  taskName: string;
  taskKind: FarmLogKind | null;
  plotId: string | null;
  startDate: string | null;
  endDate: string | null;
  workerNames: string[];
  note: string;
  supplies: { supplyId: string; quantity: string | null }[];
}

export interface IncidentAnswer {
  kind: 'incident';
  heard: string;
  description: string;
  plotId: string | null;
}

export interface BillAnswer {
  kind: 'bill';
  heard: string;
  boughtOn: string | null;
  total: string | null;
  items: BillItemAnswer[];
}

export interface BillItemAnswer {
  name: string;
  category: SupplyCategory;
  // null là chưa có trong Kho
  supplyId: string | null;
  quantity: string | null;
  unit: string;
  unitPrice: string | null;
  amount: string | null;
}

export type Answer = TaskAnswer | IncidentAnswer | BillAnswer | { kind: 'unclear'; heard: string };

export type BillItemInput =
  | {
      target: 'stock';
      requestId: string;
      supplyId: string | null;
      name: string;
      category: SupplyCategory;
      unit: string;
      quantity: string;
      unitPrice: string | null;
    }
  | { target: 'expense'; requestId: string; name: string; amount: string };

export interface BillInput {
  boughtOn: string;
  items: BillItemInput[];
}
