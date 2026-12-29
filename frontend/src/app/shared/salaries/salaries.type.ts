import { MoneySource } from '~/shared/money-source/money-source';

export type PayMethod = 'monthly' | 'daily';

// Lương một người trong tháng. Tiền là chuỗi để không sai số, do BE tính
export interface Salary {
  staffId: string;
  name: string;
  position: string;
  workedDays: string;
  // Trống khi chưa đặt mức lương
  payMethod: PayMethod | null;
  payRate: string | null;
  amount: string | null;
  // Trống khi chưa trả
  paidOn: string | null;
  // Chỉ có khi chưa trả, lương tháng, vào làm hoặc nghỉ hẳn giữa tháng
  part: MonthPart | null;
}

// Tháng không làm trọn: lương chia theo số ngày, BE tính
export interface MonthPart {
  days: number;
  monthDays: number;
  startedOn: string | null;
  endedOn: string | null;
}

// Lương một tháng của một người, cho thẻ Tiền công
export interface MonthSalary extends Salary {
  month: string;
}

export interface SalaryReport {
  total: string;
  paid: string;
  unpaid: string;
  items: Salary[];
}

export interface RateInput {
  payMethod: PayMethod;
  payRate: string;
}

export interface PayInput extends MoneySource {
  month: string;
  paidOn: string;
  // Số tiền đang hiện trên màn hình, BE so lại trước khi ghi
  amount: string;
}
