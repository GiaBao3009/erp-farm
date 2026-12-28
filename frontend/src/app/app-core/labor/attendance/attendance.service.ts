import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { FinishQuestion, SuppliesUsed } from '~/shared/farm-work';

import {
  AssignmentDetail,
  AttendanceEntry,
  AttendanceOptions,
  CreateInput,
  DayItem,
  QueuedTick,
  TaskInput,
  TimeInput,
  Worker,
} from './attendance.type';

const URL = '/api/labor/attendance';

// Ảnh kèm theo việc, bản nhỏ hoặc bản lớn
export function taskPhotoUrl(photoId: string | null, isSmall: boolean): string | null {
  return photoId && `${URL}/photos/${photoId}?isSmall=${isSmall}`;
}

// Sóng yếu thì bỏ sau chừng này rồi gửi lại, không treo mãi
const TICK_TIMEOUT = 15_000;

@Service()
export class AttendanceService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getDay(date: () => string) {
    return httpResource<DayItem[]>(() => ({ url: URL, params: { date: date() } }));
  }

  getAssignment(id: () => string | undefined) {
    return httpResource<AssignmentDetail>(() => (id() ? `${URL}/${id()}` : undefined));
  }

  getOptions() {
    return httpResource<AttendanceOptions>(() => `${URL}/options`, {
      defaultValue: { workers: [], plots: [], tasks: [], supplies: [], lastSprays: [] },
    });
  }

  getWorkers() {
    return httpResource<Worker[]>(() => `${URL}/workers`, { defaultValue: [] });
  }

  async createAssignments(input: CreateInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async updateAssignment(id: string, input: TaskInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}`, input));
  }

  async deleteAssignment(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }

  // Hỏi máy chủ có phải nhập phân thuốc đã dùng trước khi báo xong không
  async askFinish(id: string): Promise<FinishQuestion> {
    return firstValueFrom(this.http.get<FinishQuestion>(`${URL}/${id}/finish-question`));
  }

  async setDone(id: string, isDone: boolean, suppliesUsed?: SuppliesUsed): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/done`, { isDone, suppliesUsed }));
  }

  // Gửi một lượt chấm đang chờ, trả về các lượt BE đã lưu
  async sendTick(tick: QueuedTick): Promise<AttendanceEntry[]> {
    const options = { timeout: TICK_TIMEOUT };
    if (tick.type === 'checkOut') {
      const { ids, checkOutAt } = tick;
      return firstValueFrom(
        this.http.put<AttendanceEntry[]>(`${URL}/entries/check-out`, { ids, checkOutAt }, options),
      );
    }
    const { id, workOrderId, checkInAt } = tick;
    const entry = await firstValueFrom(
      this.http.post<AttendanceEntry>(`${URL}/entries`, { id, workOrderId, checkInAt }, options),
    );
    return [entry];
  }

  // Ghi bù giờ cho người quên điểm danh
  async addEntry(id: string, workOrderId: string, time: TimeInput): Promise<void> {
    const body = { id, workOrderId, ...time, isManual: true };
    await firstValueFrom(this.http.post(`${URL}/entries`, body));
  }

  async updateEntry(id: string, time: TimeInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/entries/${id}`, time));
  }

  async deleteEntry(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/entries/${id}`));
  }

  async updateWorker(worker: Worker): Promise<void> {
    const { id, name, isActive } = worker;
    await firstValueFrom(this.http.put(`${URL}/workers/${id}`, { name, isActive }));
  }
}
