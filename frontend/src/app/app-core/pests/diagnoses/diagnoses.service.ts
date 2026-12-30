import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { PestSuccess, Treatment } from '~/shared/pest-library/library.type';

import {
  DiagnosisInput,
  DiagnosisPage,
  DiagnosisState,
  MedicineHints,
  PestSummary,
  PlotOption,
} from './diagnoses.type';

const URL = '/api/pests/diagnoses';

@Service()
export class DiagnosesService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  // `days` trống là xem tất cả
  getDiagnoses(days: () => string, state: () => DiagnosisState | '', page: () => number) {
    return httpResource<DiagnosisPage>(
      () => ({
        url: URL,
        params: {
          page: page(),
          ...(days() && { days: days() }),
          ...(state() && { state: state() }),
        },
      }),
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  // AI đã bật chưa, đoán đúng mấy lần
  getSummary() {
    return httpResource<PestSummary>(() => `${URL}/summary`, {
      defaultValue: { isEnabled: false, checkedCount: 0, rightCount: 0, waitingCount: 0 },
    });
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

  // Những lần xử lý khỏi hoặc có đỡ
  getSuccesses() {
    return httpResource<PestSuccess[]>(() => `${URL}/successes`, { defaultValue: [] });
  }

  // Nhóm thuốc Kho có và lần phun trước ở đồi của ảnh này. Trống mã thì không tải
  getMedicines(id: () => string | undefined) {
    return httpResource<MedicineHints>(
      () => {
        const value = id();
        return value ? `${URL}/${value}/medicines` : undefined;
      },
      { defaultValue: { inStock: [], lastGroups: [] } },
    );
  }

  // Trả về mã ảnh. `null` là gửi lại ảnh đã lưu
  create(input: DiagnosisInput): Promise<string | null> {
    return firstValueFrom(this.http.post<string | null>(URL, input));
  }

  // Hỏi AI nghi bệnh gì. Đã có câu trả lời thì máy chủ không hỏi lại
  async ask(id: string): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/guesses`, null));
  }

  // Bệnh thật. `null` là đã xem mà vẫn chưa rõ
  async verify(id: string, disease: string | null): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/disease`, { disease }));
  }

  async saveOutcome(id: string, treatment: Treatment): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/outcome`, treatment));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
