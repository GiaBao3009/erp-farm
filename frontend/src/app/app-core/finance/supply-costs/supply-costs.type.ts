import type { VI } from '~/shared/i18n/vi';

// Một vật tư mua về trong tháng. Số lượng, tiền là chuỗi để không sai số
export interface BoughtSupply {
  supplyId: string;
  name: string;
  category: keyof typeof VI.warehouse.categories;
  unit: string;
  quantity: string;
  amount: string;
  unpricedCount: number;
}

export interface UsedSupply {
  supplyId: string;
  name: string;
  unit: string;
  quantity: string;
  amount: string;
  // Lấy từ phiếu nhập chưa ghi giá nên số tiền đang thiếu
  hasUnpriced: boolean;
}

// Vật tư một đồi đã dùng. hillName null là dùng chung cả vườn
export interface HillUse {
  hillName: string | null;
  amount: string;
  supplies: UsedSupply[];
}

export interface SupplyReport {
  boughtAmount: string;
  usedAmount: string;
  bought: BoughtSupply[];
  hills: HillUse[];
}
