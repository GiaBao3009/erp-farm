import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { FinishQuestion, SuppliesUsed } from '~/shared/farm-work';
import { asScreen } from '~/shared/screen-code';

import {
  AssignmentDetail,
  AttendanceOptions,
  CreateInput,
  DayItem,
  OpenAmount,
  QueuedTick,
  SavedStart,
  TaskInput,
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
  // Mọi việc chưa xong và việc xong hôm nay
  getDay() {
    return httpResource<DayItem[]>(() => URL);
  }

  // Tiền khoán hiện cạnh từng người. API của Chấm công không trả tiền nên phải hỏi mục Tiền công
  getOpenAmounts(isAllowed: () => boolean) {
    return httpResource<OpenAmount[]>(() =>
      isAllowed()
        ? { url: '/api/labor/work-orders/open-amounts', headers: asScreen('labor.work-orders') }
        : undefined,
    );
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

  // Gửi một lượt Vào làm đang chờ
  async sendTick({ id, workOrderId, checkInAt }: QueuedTick): Promise<SavedStart> {
    const body = { id, workOrderId, checkInAt };
    return firstValueFrom(
      this.http.post<SavedStart>(`${URL}/entries`, body, { timeout: TICK_TIMEOUT }),
    );
  }

  // Bấm nhầm Vào làm: về lại chưa vào làm
  async undoStart(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}/start`));
  }

  async updateWorker(worker: Worker): Promise<void> {
    const { id, name, isActive } = worker;
    await firstValueFrom(this.http.put(`${URL}/workers/${id}`, { name, isActive }));
  }
}
