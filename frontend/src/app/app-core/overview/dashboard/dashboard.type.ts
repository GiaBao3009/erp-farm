import { FarmLogKind } from '~/shared/farm-work';
import { IconName } from '~/shared/icon/icon';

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
  // Sự cố chưa xử lý
  openIncidents: OpenIncident[] | null;
  // Đồi đang cách ly thuốc
  quarantines: Quarantine[] | null;
}

export interface OpenIncident {
  id: string;
  description: string;
  // null là chung cả vườn
  hillName: string | null;
}

export interface Quarantine {
  hillName: string;
  until: string;
}

// Lần gần nhất của một loại việc
export interface RecentWork {
  kind: FarmLogKind;
  hillName: string;
  doneOn: string;
  count30Days: number;
}

export interface TimelineWork {
  id: string;
  kind: FarmLogKind;
  hillName: string;
  doneOn: string;
  note: string;
}

export interface History {
  date: string;
  recent: RecentWork[];
  timeline: TimelineWork[];
}

// Một dòng trong pop-up Thông báo
export interface Notice {
  id: string;
  icon: IconName;
  tone: 'danger' | 'warning' | 'info';
  title: string;
  note: string;
  link: string;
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
