import { FarmLogKind } from '~/shared/farm-work';

export interface HillSummary {
  id: string;
  name: string;
  // Vị trí trên bản đồ. null là chưa vẽ
  mapNumber: number | null;
  // 0 là đồi chưa canh tác
  activePlotCount: number;
}

// Một người trong danh sách ngày. Không có tiền
export interface DayWork {
  id: string;
  workerName: string;
  taskName: string;
  plotId: string;
  hillName: string;
  startDate: string;
  endDate: string;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  entries: { checkOutAt: string | null }[];
}

export interface PayrollSummary {
  unpricedCount: number;
  unpaidCount: number;
}

// Vật tư xuống dưới mức tối thiểu
export interface LowSupply {
  id: string;
  name: string;
  unit: string;
  quantity: string;
  minQuantity: string;
}

export interface Suggestion {
  hillId: string;
  hillName: string;
  stageName: string;
  taskName: string;
  kind: FarmLogKind;
}

export interface FarmLocation {
  latitude: number;
  longitude: number;
}

export interface Dashboard {
  date: string;
  hills: HillSummary[];
  // Tọa độ vườn. null là chưa khai báo ở máy chủ
  location: FarmLocation | null;
  // null là không có quyền xem
  labor: { today: DayWork[] } | null;
  payroll: PayrollSummary | null;
  lowSupplies: LowSupply[] | null;
  // Việc nên làm theo Cẩm nang, mỗi đồi một việc
  suggestions: Suggestion[] | null;
}

// Hạn của một việc: đã trễ, hết hạn hôm nay, còn hạn
export type JobDue = 'late' | 'today' | 'upcoming';

// Những người cùng việc, cùng lô, cùng ngày gom thành một dòng
export interface Job {
  key: string;
  taskName: string;
  hillName: string;
  endDate: string;
  due: JobDue;
  // Số ngày trễ hoặc số ngày còn lại
  days: number;
  workerNames: string[];
}

export type HillStatus = 'late' | 'today' | 'onTime' | 'idle' | 'forest';

export interface HillView {
  id: string;
  name: string;
  mapNumber: number | null;
  status: HillStatus;
  jobCount: number;
}
