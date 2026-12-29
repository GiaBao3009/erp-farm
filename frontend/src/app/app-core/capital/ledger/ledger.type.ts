import { MoneySource } from '~/shared/money-source/money-source';

// Thứ tự hiện trên màn hình
export const INCOME_KINDS = [
  'contribution',
  'loan',
  'other_income',
  'deposit_interest',
  'deposit_withdrawal',
  'advance_return',
  'member_advance',
] as const;

export const SPENDING_KINDS = [
  'land_purchase',
  'asset_purchase',
  'loan_interest',
  'loan_repayment',
  'deposit',
  'advance',
  'member_advance_return',
  // Chỉ sinh ra khi trả ở Còn phải trả
  'supplier_payment',
] as const;

// Chuyển giữa tiền mặt và ngân hàng, quỹ không đổi
export const TRANSFER_KINDS = ['cash_withdrawal', 'cash_deposit'] as const;

export const CAPITAL_KINDS = [...INCOME_KINDS, ...SPENDING_KINDS, ...TRANSFER_KINDS] as const;

export type CapitalKind = (typeof CAPITAL_KINDS)[number];

// Tiền là chuỗi để không sai số
export interface CapitalEntry extends MoneySource {
  id: string;
  kind: CapitalKind;
  enteredOn: string;
  amount: string;
  party: string;
  note: string;
}

export interface CapitalPage {
  items: CapitalEntry[];
  hasMore: boolean;
}

export interface KindTotal {
  kind: CapitalKind;
  amount: string;
}

// Một người hoặc ngân hàng cho vay
export interface Lender {
  name: string;
  borrowed: string;
  repaid: string;
  left: string;
  interest: string;
}

export interface CapitalSummary {
  // Chỉ có những loại đã ghi ít nhất một khoản
  totals: KindTotal[];
  // Tiền còn trong quỹ, và mọi khoản ở menu Chi phí từ trước tới nay
  fundLeft: string;
  // Hai chỗ cộng lại bằng `fundLeft`
  cashLeft: string;
  bankLeft: string;
  farmCost: string;
  memberAdvanceLeft: string;
  // Vườn còn nợ tiền trả hộ của từng người
  memberDebts: { name: string; amount: string }[];
  members: { name: string; amount: string }[];
  lenders: Lender[];
  loanLeft: string;
  depositLeft: string;
  advanceLeft: string;
}

export interface CapitalInput extends MoneySource {
  requestId: string;
  kind: CapitalKind;
  enteredOn: string;
  amount: string;
  party: string;
  note: string;
  // Chỉ có ở Vay tiền: ngày đáo hạn, lãi suất phần trăm một năm (chỉ để xem)
  dueOn: string | null;
  annualRate: string | null;
  // Chỉ có ở Trả nợ gốc, null là không rõ khoản nào
  loanId: string | null;
}

// Tiền vào, tiền ra trong một tháng. Mọi số tổng do BE tính
export interface MonthFlow {
  opening: string;
  income: string;
  spending: string;
  closing: string;
}

// Một khoản vay, nợ còn lại do BE tính
export interface Loan {
  id: string;
  party: string;
  enteredOn: string;
  amount: string;
  note: string;
  dueOn: string | null;
  annualRate: string | null;
  repaid: string;
  left: string;
  // null là không có ngày đáo hạn, số âm là quá hạn
  daysLeft: number | null;
}

// `similar`: trong app đã có khoản cùng ngày, cùng số tiền
export type ImportStatus = 'new' | 'similar' | 'error';

// Một dòng trong file Excel. Ô đọc không được thì null
export interface ImportRow extends MoneySource {
  row: number;
  status: ImportStatus;
  message: string;
  enteredOn: string | null;
  kind: string;
  party: string;
  note: string;
  amount: string | null;
  dueOn: string | null;
}

export interface ImportPreview {
  // Số dòng đã nạp từ lần trước, không có trong `rows`
  savedCount: number;
  rows: ImportRow[];
}
