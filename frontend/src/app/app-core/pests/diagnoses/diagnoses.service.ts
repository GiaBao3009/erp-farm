import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { DiagnosisInput, DiagnosisPage, PlotOption } from './diagnoses.type';

const URL = '/api/pests/diagnoses';

@Service()
export class DiagnosesService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  // `days` trống là xem tất cả
  getDiagnoses(days: () => string, page: () => number) {
    return httpResource<DiagnosisPage>(
      () => ({ url: URL, params: { page: page(), ...(days() && { days: days() }) } }),
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  getPlots() {
    return httpResource<PlotOption[]>(() => `${URL}/plots`, { defaultValue: [] });
  }

  // Tải ảnh lớn của dòng đang mở. Chưa mở dòng nào thì không tải
  getPhoto(id: () => string | undefined) {
    return httpResource.blob(() => {
      const value = id();
      return value ? `${URL}/${value}/photo` : undefined;
    });
  }

  async create(input: DiagnosisInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
