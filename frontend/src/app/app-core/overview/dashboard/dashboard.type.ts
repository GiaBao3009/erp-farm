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
  plotName: string;
  hillName: string;
  startDate: string;
  endDate: string;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  entries: { checkOutAt: string | null }[];
}

export interface DailyCount {
  date: string;
  workerCount: number;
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

export type FarmLogKind =
  'fertilizing' | 'spraying' | 'watering' | 'pruning' | 'mowing' | 'flower_treatment' | 'other';

export interface RecentLog {
  id: string;
  kind: FarmLogKind;
  plotName: string;
  hillName: string;
  doneOn: string;
  supplies: { name: string; unit: string; quantity: string }[];
}

// Lô đang cách ly thuốc tới hết ngày trước `until`
export interface Quarantine {
  plotId: string;
  plotName: string;
  hillName: string;
  until: string;
}

export interface FarmingSummary {
  recentLogs: RecentLog[];
  quarantines: Quarantine[];
}

export interface Dashboard {
  date: string;
  hills: HillSummary[];
  // null là không có quyền xem
  labor: { today: DayWork[]; dailyCounts: DailyCount[] } | null;
  payroll: PayrollSummary | null;
  farming: FarmingSummary | null;
  lowSupplies: LowSupply[] | null;
}

// Hạn của một việc: đã trễ, hết hạn hôm nay, còn hạn
export type JobDue = 'late' | 'today' | 'upcoming';

// Những người cùng việc, cùng lô, cùng ngày gom thành một dòng
export interface Job {
  key: string;
  taskName: string;
  plotName: string;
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
