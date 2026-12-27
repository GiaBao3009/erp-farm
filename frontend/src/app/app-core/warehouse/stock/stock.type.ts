export type SupplyCategory = 'fertilizer' | 'pesticide' | 'tool' | 'other';

export const SUPPLY_CATEGORIES: readonly SupplyCategory[] = [
  'fertilizer',
  'pesticide',
  'tool',
  'other',
];

export interface SupplyInput {
  name: string;
  category: SupplyCategory;
  unit: string;
  // null là không báo sắp hết
  minQuantity: string | null;
  // Theo nhãn, chỉ có ở thuốc
  quarantineDays: number | null;
  isActive: boolean;
}

export interface Supply extends SupplyInput {
  id: string;
  quantity: string;
  isLow: boolean;
  // null khi chưa ghi giá, hoặc không có quyền xem tiền
  value: string | null;
  hasUnpriced: boolean;
}

export interface StockOverview {
  receiptsToday: number;
  issuesToday: number;
  // null là không có quyền xem tiền
  value: { total: string; unpricedCount: number } | null;
  supplies: Supply[];
}

export interface PlotOption {
  id: string;
  name: string;
  hillName: string;
}

export interface ReceiptInput {
  requestId: string;
  supplyId: string;
  quantity: string;
  unitPrice: string | null;
  movedOn: string;
  note: string;
}

export interface IssueInput {
  requestId: string;
  supplyId: string;
  quantity: string;
  // null là dùng chung cả vườn
  plotId: string | null;
  movedOn: string;
  note: string;
}

export interface Movement {
  id: string;
  kind: 'receipt' | 'issue';
  supplyName: string;
  unit: string;
  quantity: string;
  unitPrice: string | null;
  movedOn: string;
  plotName: string | null;
  hillName: string | null;
  note: string;
  createdByName: string;
  isReversed: boolean;
  // Do nhật ký canh tác tự tạo, chỉ hủy được ở nhật ký
  isFromFarmLog: boolean;
}

export interface MovementPage {
  items: Movement[];
  hasMore: boolean;
}
