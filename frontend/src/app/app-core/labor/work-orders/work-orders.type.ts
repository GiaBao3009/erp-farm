import { SuppliesUsed } from '~/shared/farm-work';
import { MoneySource } from '~/shared/money-source/money-source';
import { MonthSalary } from '~/shared/salaries/salaries.type';

export type PricingMethod = 'lump_sum' | 'quantity' | 'area';

export type WorkOrderStatus = 'in_progress' | 'done' | 'paid';

// Việc khoán của một người. Tiền và khối lượng là chuỗi để không sai số
export interface WorkOrder {
  id: string;
  workerId: string;
  workerName: string;
  taskName: string;
  // null là tất cả các đồi
  plotId: string | null;
  hillName: string | null;
  startDate: string;
  endDate: string;
  // null là chưa điền tiền
  pricingMethod: PricingMethod | null;
  quantity: string | null;
  unit: string | null;
  unitPrice: string | null;
  amount: string | null;
  status: WorkOrderStatus;
  doneAt: string | null;
  paidAt: string | null;
  note: string;
  // Qua ngày kết thúc mà chưa xong, hoặc xong sau ngày kết thúc
  isLate: boolean;
  deduction: string;
  deductionReason: string;
  paidAmount: string | null;
  // Cộng các lần đã trả, kể cả ứng trước, và số còn phải trả. BE tính
  paidSoFar: string;
  leftAmount: string | null;
}

// Một lần trả cho thợ
export interface Payment extends MoneySource {
  id: string;
  paidOn: string;
  amount: string;
  note: string;
}

export interface PaymentInput extends MoneySource {
  requestId: string;
  paidOn: string;
  amount: string;
  note: string;
}

export interface WorkOrderDetail extends WorkOrder {
  // Tên những người khác cùng việc, cùng lô, cùng ngày mà chưa có tiền
  sameUnpricedWorkers: string[];
  payments: Payment[];
}

export interface PricingInput {
  pricingMethod: PricingMethod;
  quantity: string | null;
  unit: string | null;
  unitPrice: string | null;
  // Chỉ gửi khi khoán trọn gói, cách khác thì BE tự tính
  amount: string | null;
  applyToSame: boolean;
}

// `paidFrom`, `payer` chỉ gửi khi thanh toán
export interface StatusInput extends Partial<MoneySource> {
  status: WorkOrderStatus;
  // Chỉ gửi khi thanh toán, null là không trừ
  deduction?: string | null;
  deductionReason?: string;
  // Chỉ gửi khi báo xong việc có phân thuốc
  suppliesUsed?: SuppliesUsed;
}

export interface WorkOrderFilter {
  status?: WorkOrderStatus;
  unpriced?: boolean;
  priced?: boolean;
}

// Đầu thẻ Tiền công. Phần lương là null khi không có quyền xem lương, tổng cũng không gồm lương
export interface Wages {
  dueTotal: string;
  jobs: {
    dueAmount: string;
    dueCount: number;
    lateCount: number;
    unpricedCount: number;
    doingCount: number;
  };
  salaryDueAmount: string | null;
  salaries: {
    // Mọi tháng có chấm công mà chưa trả
    due: MonthSalary[];
    // Đang làm mà chưa đặt mức lương
    unrated: { staffId: string; name: string; position: string }[];
    // Các lần trả gần đây
    paid: MonthSalary[];
  } | null;
  paidThisMonth: string;
}

export interface WorkOrderPage {
  items: WorkOrder[];
  hasMore: boolean;
}
