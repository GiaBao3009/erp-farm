import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { asScreen } from '~/shared/screen-code';

import { DayInput, PlotOption, StaffInput, StaffMonth, WorkInput } from './staff.type';

const URL = '/api/labor/staff';
// Trang Chấm công cũng gọi, nên luôn ghi rõ là mục Nhân sự
const headers = asScreen('labor.staff');

@Service()
export class StaffService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component. `month` là một ngày bất kỳ trong tháng
  getMonth(month: () => string) {
    return httpResource<StaffMonth[]>(() => ({ url: URL, params: { month: month() }, headers }));
  }

  getPlots() {
    return httpResource<PlotOption[]>(() => ({ url: `${URL}/plots`, headers }), {
      defaultValue: [],
    });
  }

  // Có id là sửa, không có là thêm mới
  async save(id: string | undefined, input: StaffInput): Promise<void> {
    await firstValueFrom(
      id
        ? this.http.put(`${URL}/${id}`, input, { headers })
        : this.http.post(URL, input, { headers }),
    );
  }

  // Nghỉ hẳn từ hôm nay, hoặc cho làm lại
  async setLeft(id: string, isLeft: boolean): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/left`, { isLeft }, { headers }));
  }

  async markDay(id: string, input: DayInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/days`, input, { headers }));
  }

  async addWork(id: string, input: WorkInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/works`, input, { headers }));
  }

  async removeWork(id: string, workId: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}/works/${workId}`, { headers }));
  }
}
