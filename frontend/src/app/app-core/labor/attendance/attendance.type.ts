import { FarmLogKind, LastSpray, PlannedSupply, SupplyOption, SupplyUse } from '~/shared/farm-work';
import { ShrunkPhoto } from '~/shared/shrink-photo';

export type AssignmentStatus = 'in_progress' | 'done' | 'paid';

// Việc của một người. Không có tiền vì tổ trưởng xem được
export interface Assignment {
  id: string;
  workerName: string;
  taskName: string;
  taskKind: FarmLogKind;
  // null là tất cả các đồi đang canh tác
  plotId: string | null;
  hillName: string | null;
  startDate: string;
  endDate: string;
  status: AssignmentStatus;
  isLate: boolean;
  note: string;
  // null là không có ảnh. Mọi người làm chung việc dùng một ảnh
  photoId: string | null;
  // Vật tư dự kiến cho cả việc
  supplies: PlannedSupply[];
}

// Một việc kèm những người làm chung, cho form sửa và nút Giao lại
export interface AssignmentDetail extends Assignment {
  coworkers: { id: string; name: string }[];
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
  // null là tất cả các đồi
  plotId: string | null;
  startDate: string;
  endDate: string;
  note: string;
  // Không gửi thì giữ như cũ
  supplies?: SupplyUse[];
  photo?: 'keep' | 'remove' | { replace: ShrunkPhoto };
}

// Thợ được chọn trong form. workerId null là tên mới, BE sẽ tạo
export interface SelectedWorker {
  requestId: string;
  workerId: string | null;
  workerName: string;
  // Tiền khoán của riêng người này như đang gõ. Trống là điền sau
  amount: string;
}

export interface CreateInput extends TaskInput {
  workers: (Omit<SelectedWorker, 'amount'> & { amount: string | null })[];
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
  supplies: SupplyOption[];
  // Lần dùng thuốc gần nhất của từng đồi
  lastSprays: LastSpray[];
}

// Lượt chấm nằm chờ gửi trên máy
export type QueuedTick =
  | { type: 'checkIn'; id: string; workOrderId: string; checkInAt: string; workerName: string }
  | { type: 'checkOut'; ids: string[]; checkOutAt: string };
