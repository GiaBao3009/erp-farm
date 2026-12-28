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
