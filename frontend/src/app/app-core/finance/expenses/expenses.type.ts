// Tiền là chuỗi để không sai số
export interface Expense {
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
}

export interface ExpenseInput {
  requestId: string;
  spentOn: string;
  amount: string;
  note: string;
}
