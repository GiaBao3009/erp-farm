import { FarmLogKind } from '~/shared/farm-work';
import { ShrunkPhoto } from '~/shared/shrink-photo';
import { TreeAge } from '~/shared/tree-age';

// Lô ngầm: mỗi đồi có một lô, không hiện trên màn hình. Việc, nhật ký, kho gắn theo mã lô
export interface Plot {
  id: string;
  treeCount: number | null;
  plantingYear: number | null;
  // Từ 1 đến 12
  plantingMonth: number | null;
  // null khi chưa đủ tháng và năm trồng
  age: TreeAge | null;
  isActive: boolean;
}

export interface Hill {
  id: string;
  name: string;
  // Số ha dạng chuỗi, null khi chưa đo
  areaHa: string | null;
  plots: Plot[];
  // Số cây chết chưa trồng dặm
  missingTotal: number;
  // Dòng nhật ký mới nhất, null khi chưa ghi hoặc không được xem nhật ký
  lastLog: LastLog | null;
}

export interface LastLog {
  kind: FarmLogKind;
  note: string;
  doneOn: string;
}

export type HillInput = Pick<Hill, 'name' | 'areaHa'> & Omit<Plot, 'id' | 'age'>;

export type TreeChangeKind = 'dead' | 'replanted';

// Một lần cây chết hoặc trồng dặm
export interface TreeChange {
  id: string;
  kind: TreeChangeKind;
  quantity: number;
  changedOn: string;
  note: string;
  // Cây ở đâu trong đồi, ví dụ "Hàng 3 cây 12"
  place: string;
  hasPhoto: boolean;
  // Còn bao nhiêu cây chưa dặm ở chỗ này
  missing: number;
  createdByName: string;
}

export interface TreeBook {
  hillName: string;
  // Số cây đang sống, null là chưa ghi số cây của đồi
  treeCount: number | null;
  deadTotal: number;
  replantedTotal: number;
  missingTotal: number;
  // Những chỗ cây chết chưa dặm đủ
  missing: TreeChange[];
  changes: TreeChange[];
}

export interface TreeChangeInput {
  requestId: string;
  plotId: string;
  kind: TreeChangeKind;
  quantity: number;
  changedOn: string;
  note: string;
  place: string;
  photo: ShrunkPhoto | null;
  // Trồng dặm vào chỗ cây chết nào, null là trồng thêm chỗ khác
  deadChangeId: string | null;
}

// Thợ khoán có tên trong danh sách hôm nay. Không có tiền
export interface WorkerToday {
  id: string;
  workerName: string;
  taskName: string;
  // null là tất cả các đồi
  plotId: string | null;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  // Ngày bấm Vào làm, null là chưa vào làm
  startedOn: string | null;
}

// Quản lý vườn, kỹ thuật đã ghi hôm nay ở đồi này
export interface StaffToday {
  id: string;
  name: string;
  // null là tất cả các đồi
  plotId: string | null;
  kind: FarmLogKind;
  note: string;
}

export interface PlotsToday {
  workers: WorkerToday[];
  staff: StaffToday[];
}
