import { CapitalKind } from '~/shared/capital/capital.type';
import { MoneySource } from '~/shared/money-source/money-source';

// Khoản ghi ở menu khác, trong Sổ ghi chỉ để xem
export const FARM_KINDS = ['labor', 'salary', 'supply', 'expense'] as const;

export type FarmKind = (typeof FARM_KINDS)[number];

export type BookKind = CapitalKind | FarmKind;

export type Direction = 'income' | 'spending' | 'transfer';

// Một dòng trong Sổ ghi. Tiền là chuỗi để không sai số
export interface BookLine extends MoneySource {
  // null là dòng gộp: người xem không được thấy tên người lãnh
  id: string | null;
  kind: BookKind;
  direction: Direction;
  movedOn: string;
  amount: string;
  party: string;
  note: string;
  // Ngày đó quỹ tăng giảm bao nhiêu, do BE tính
  dayTotal: string;
}

export interface BookPage {
  items: BookLine[];
  hasMore: boolean;
}

export interface BookFilter {
  direction: Direction | '';
  kind: BookKind | '';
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
