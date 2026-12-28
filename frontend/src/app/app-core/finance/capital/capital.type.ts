// Thứ tự hiện trên màn hình
export const CAPITAL_KINDS = [
  'contribution',
  'loan',
  'loan_repayment',
  'loan_interest',
  'investment',
  'deposit',
  'deposit_withdrawal',
  'deposit_interest',
  'advance',
  'advance_return',
] as const;

export type CapitalKind = (typeof CAPITAL_KINDS)[number];

// Tiền là chuỗi để không sai số
export interface CapitalEntry {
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

export interface CapitalSummary {
  // Chỉ có những loại đã ghi ít nhất một khoản
  totals: { kind: CapitalKind; amount: string }[];
  loanLeft: string;
  depositLeft: string;
  advanceLeft: string;
}

export interface CapitalInput {
  requestId: string;
  kind: CapitalKind;
  enteredOn: string;
  amount: string;
  party: string;
  note: string;
}
