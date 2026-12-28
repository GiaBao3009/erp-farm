import { FarmLogKind } from '~/shared/farm-work';

export interface Plot {
  id: string;
  hillId: string;
  name: string;
  // Số ha dạng chuỗi, null khi chưa đo
  areaHa: string | null;
  treeCount: number | null;
  plantingYear: number | null;
  isActive: boolean;
}

export interface Hill {
  id: string;
  name: string;
  areaHa: string | null;
  plots: Plot[];
}

export type PlotInput = Omit<Plot, 'id'>;

export type HillInput = Pick<Hill, 'name' | 'areaHa'>;

// Thợ khoán có tên trong danh sách hôm nay. Không có tiền
export interface WorkerToday {
  id: string;
  workerName: string;
  taskName: string;
  plotId: string;
  plotName: string;
  status: 'in_progress' | 'done' | 'paid';
  isLate: boolean;
  entries: { checkOutAt: string | null }[];
}

// Quản lý vườn, kỹ thuật đã ghi hôm nay ở lô này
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
