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
  // null là tất cả các đồi đang canh tác
  plotId: string | null;
  hillName: string | null;
  startDate: string;
  endDate: string;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  // Ngày bấm Vào làm, null là chưa vào làm
  startedOn: string | null;
}

export interface LaborSummary {
  // Mỗi người một lần: thợ khoán đã vào làm mà chưa xong, cộng người làm tháng hôm nay
  // được chấm cả ngày hoặc nửa ngày
  peopleCount: number;
  today: DayWork[];
}

// Một ô trong hàng biểu tượng của điện thoại
export interface AreaLink {
  icon: IconName;
  title: string;
  link: string;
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
  // Khóa tải ảnh vệ tinh, null thì bản đồ chỉ có hình vẽ
  imageryKey: string | null;
  // null là không có quyền xem
  labor: LaborSummary | null;
  payroll: PayrollSummary | null;
  lowSupplies: LowSupply[] | null;
  // Việc nên làm theo Cẩm nang, mỗi đồi một việc
  suggestions: Suggestion[] | null;
  // Số đồi có việc nên làm trong gợi ý AI tự soạn sáng thứ Hai
  weeklyAdviceCount: number | null;
  // Sự cố chưa xử lý
  openIncidents: OpenIncident[] | null;
  // Đồi đang cách ly thuốc
  quarantines: Quarantine[] | null;
  // Khoản vay, khoản hẹn trả còn trong 30 ngày hoặc đã quá hạn
  loansDue: MoneyDue[] | null;
  payablesDue: MoneyDue[] | null;
}

export interface MoneyDue {
  id: string;
  party: string;
  left: string;
  // Số âm là quá hạn
  daysLeft: number;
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
  // null là tất cả các đồi
  hillName: string | null;
  doneOn: string;
  count30Days: number;
}

export interface TimelineWork {
  id: string;
  kind: FarmLogKind;
  // null là tất cả các đồi
  hillName: string | null;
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
  queryParams?: Record<string, string>;
}

// Hạn của một việc: đã trễ, hết hạn hôm nay, còn hạn
export type JobDue = 'late' | 'today' | 'upcoming';

// Những người cùng việc, cùng lô, cùng ngày gom thành một dòng
export interface Job {
  key: string;
  taskName: string;
  // null là tất cả các đồi
  hillName: string | null;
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
