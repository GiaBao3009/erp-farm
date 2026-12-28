// Một thợ trong tháng. Tiền là chuỗi để không sai số
export interface WorkerReport {
  workerId: string;
  workerName: string;
  doneCount: number;
  doneAmount: string;
  paidAmount: string;
  // Cộng dồn cả các tháng trước
  unpaidAmount: string;
  // Việc đã xong mà chưa ghi tiền khoán
  unpricedCount: number;
}
