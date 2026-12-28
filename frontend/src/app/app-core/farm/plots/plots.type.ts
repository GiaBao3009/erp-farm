import { FarmLogKind } from '~/shared/farm-work';

// Lô ngầm: mỗi đồi có một lô, không hiện trên màn hình. Việc, nhật ký, kho gắn theo mã lô
export interface Plot {
  id: string;
  treeCount: number | null;
  plantingYear: number | null;
  isActive: boolean;
}

export interface Hill {
  id: string;
  name: string;
  // Số ha dạng chuỗi, null khi chưa đo
  areaHa: string | null;
  plots: Plot[];
}

export type HillInput = Pick<Hill, 'name' | 'areaHa'> & Omit<Plot, 'id'>;

export type TreeChangeKind = 'dead' | 'replanted';

// Một lần cây chết hoặc trồng dặm
export interface TreeChange {
  id: string;
  kind: TreeChangeKind;
  quantity: number;
  changedOn: string;
  note: string;
  createdByName: string;
}

export interface TreeBook {
  hillName: string;
  // Số cây đang sống, null là chưa ghi số cây của đồi
  treeCount: number | null;
  deadTotal: number;
  replantedTotal: number;
  changes: TreeChange[];
}

export interface TreeChangeInput {
  requestId: string;
  plotId: string;
  kind: TreeChangeKind;
  quantity: number;
  changedOn: string;
  note: string;
}

// Thợ khoán có tên trong danh sách hôm nay. Không có tiền
export interface WorkerToday {
  id: string;
  workerName: string;
  taskName: string;
  plotId: string;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  entries: { checkOutAt: string | null }[];
}

// Quản lý vườn, kỹ thuật đã ghi hôm nay ở đồi này
export interface StaffToday {
  id: string;
  name: string;
  plotId: string;
  kind: FarmLogKind;
  note: string;
}

export interface PlotsToday {
  workers: WorkerToday[];
  staff: StaffToday[];
}
