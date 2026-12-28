import { FarmLogKind } from '~/shared/farm-work';

export type DayStatus = 'full' | 'half' | 'off';

export interface StaffDay {
  date: string;
  status: DayStatus;
  works: DayWork[];
}

// Trong ngày ở đồi nào, làm gì
export interface DayWork {
  id: string;
  // null là tất cả các đồi
  hillName: string | null;
  kind: FarmLogKind;
  note: string;
}

export interface WorkInput {
  date: string;
  // null là tất cả các đồi
  plotId: string | null;
  kind: FarmLogKind;
  note: string;
}

export interface PlotOption {
  id: string;
  name: string;
  hillName: string;
}

// Một nhân sự trong tháng đang xem. Không có tiền: người chấm công không được thấy lương
export interface StaffMonth {
  id: string;
  name: string;
  position: string;
  isActive: boolean;
  // Do BE cộng, nửa ngày tính 0,5
  workedDays: string;
  offDays: number;
  // Tháng đã trả lương thì khóa
  isLocked: boolean;
  days: StaffDay[];
}

export interface StaffInput {
  name: string;
  position: string;
  isActive: boolean;
}

// status trống là bỏ chấm ngày đó
export interface DayInput {
  date: string;
  status: DayStatus | null;
}
