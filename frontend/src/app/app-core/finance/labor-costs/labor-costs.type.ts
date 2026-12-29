// Một thợ trong tháng. Tiền là chuỗi để không sai số
export interface WorkerReport {
  workerId: string;
  workerName: string;
  doneCount: number;
  doneAmount: string;
  paidAmount: string;
  // Cộng dồn cả các tháng trước
  unpaidAmount: string;
  // Đã ứng cho việc chưa xong, cộng dồn
  advanceAmount: string;
  // Việc đã xong mà chưa ghi tiền khoán
  unpricedCount: number;
  // Còn việc đã xong mà chưa trả, kể cả việc chưa ghi tiền
  isUnpaid: boolean;
}

// Tổng cả vườn và từng thợ, mọi số tổng do BE tính
export interface LaborReport {
  doneCount: number;
  doneAmount: string;
  paidAmount: string;
  unpaidAmount: string;
  // Đã ứng cho việc chưa xong, cộng dồn
  advanceAmount: string;
  unpricedCount: number;
  workers: WorkerReport[];
}

export type PaymentFilter = 'all' | 'unpaid' | 'paid';
