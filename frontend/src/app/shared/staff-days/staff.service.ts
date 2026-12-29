import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { DayInput, PlotOption, StaffInput, StaffMonth, WorkInput } from './staff.type';

const URL = '/api/labor/staff';

@Service()
export class StaffService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component. `month` là một ngày bất kỳ trong tháng
  getMonth(month: () => string) {
    return httpResource<StaffMonth[]>(() => ({ url: URL, params: { month: month() } }));
  }

  getPlots() {
    return httpResource<PlotOption[]>(() => `${URL}/plots`, { defaultValue: [] });
  }

  // Có id là sửa, không có là thêm mới
  async save(id: string | undefined, input: StaffInput): Promise<void> {
    await firstValueFrom(id ? this.http.put(`${URL}/${id}`, input) : this.http.post(URL, input));
  }

  async markDay(id: string, input: DayInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/days`, input));
  }

  async addWork(id: string, input: WorkInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/works`, input));
  }

  async removeWork(id: string, workId: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}/works/${workId}`));
  }
}
