import { FarmLogKind } from '~/shared/farm-work';

export type AssignmentStatus = 'in_progress' | 'done' | 'paid';

// Việc của một người. Không có tiền vì tổ trưởng xem được
export interface Assignment {
  id: string;
  workerName: string;
  taskName: string;
  taskKind: FarmLogKind;
  plotId: string;
  plotName: string;
  hillName: string;
  startDate: string;
  endDate: string;
  status: AssignmentStatus;
  isLate: boolean;
  note: string;
}

// Một lần vào làm rồi về
export interface AttendanceEntry {
  id: string;
  workOrderId: string;
  workDate: string;
  checkInAt: string;
  // null là chưa về
  checkOutAt: string | null;
  // Giờ do người nhập tay
  isTimeEdited: boolean;
  // Chỉ có trên máy: chưa gửi được lên BE
  isWaiting?: boolean;
}

// Một dòng trong danh sách ngày
export interface DayItem extends Assignment {
  entries: AttendanceEntry[];
}

export interface TaskInput {
  taskName: string;
  // Trống khi form chưa chọn
  taskKind: FarmLogKind | '';
  plotId: string;
  startDate: string;
  endDate: string;
  note: string;
}

// Thợ được chọn trong form. workerId null là tên mới, BE sẽ tạo
export interface SelectedWorker {
  requestId: string;
  workerId: string | null;
  workerName: string;
}

export interface CreateInput extends TaskInput {
  workers: SelectedWorker[];
}

export interface TimeInput {
  checkInAt: string;
  checkOutAt: string | null;
}

export interface Worker {
  id: string;
  name: string;
  isActive: boolean;
}

export interface WorkerOption {
  id: string;
  name: string;
  currentTask: string | null;
}

export interface PlotOption {
  id: string;
  name: string;
  hillId: string;
  hillName: string;
  isActive: boolean;
}

export interface AttendanceOptions {
  workers: WorkerOption[];
  plots: PlotOption[];
  // Việc gần đây, bấm vào thì điền cả tên và loại
  tasks: { name: string; kind: FarmLogKind }[];
}

// Lượt chấm nằm chờ gửi trên máy
export type QueuedTick =
  | { type: 'checkIn'; id: string; workOrderId: string; checkInAt: string; workerName: string }
  | { type: 'checkOut'; ids: string[]; checkOutAt: string };
