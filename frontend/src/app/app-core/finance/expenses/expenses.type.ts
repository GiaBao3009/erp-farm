import { MoneySource } from '~/shared/money-source/money-source';

// Tiền là chuỗi để không sai số
export interface Expense extends MoneySource {
  id: string;
  spentOn: string;
  amount: string;
  note: string;
  createdByName: string;
}

export interface ExpensePage {
  items: Expense[];
  hasMore: boolean;
}

export interface ExpenseSummary {
  total: string;
  labor: { amount: string; count: number };
  // Trống khi người xem không có quyền xem lương, `total` cũng không gồm lương
  salaries: { amount: string; count: number } | null;
  supplies: { amount: string; count: number; unpricedCount: number };
  otherAmount: string;
  otherCount: number;
  // Kỳ liền trước cùng loại. null là khoảng ngày không có kỳ trước
  previousTotal: string | null;
  // Phần trăm tăng giảm do BE tính. null là kỳ trước không chi gì
  changePercent: string | null;
}

export interface ExpenseInput extends MoneySource {
  requestId: string;
  spentOn: string;
  amount: string;
  note: string;
}
