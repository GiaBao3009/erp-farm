import { MoneySource } from '~/shared/money-source/money-source';

// `supply` chỉ do phiếu nhập kho mua chịu tạo ra
export type PayableKind = 'land' | 'asset' | 'supply' | 'other';

export const NEW_PAYABLE_KINDS: readonly PayableKind[] = ['land', 'asset', 'other'];

// Tiền là chuỗi để không sai số
export interface Payable {
  id: string;
  kind: PayableKind;
  party: string;
  amount: string;
  paid: string;
  left: string;
  incurredOn: string;
  dueOn: string | null;
  // null là không hẹn ngày, số âm là quá hẹn
  daysLeft: number | null;
  note: string;
}

export interface PayableList {
  left: string;
  items: Payable[];
}

export interface PayableInput {
  requestId: string;
  kind: PayableKind;
  party: string;
  amount: string;
  incurredOn: string;
  dueOn: string | null;
  note: string;
}

export interface PaymentInput extends MoneySource {
  requestId: string;
  paidOn: string;
  amount: string;
  note: string;
}
