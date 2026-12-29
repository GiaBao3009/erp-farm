import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Period } from '~/shared/period';

import {
  CapitalInput,
  CapitalKind,
  CapitalPage,
  CapitalSummary,
  ImportPreview,
  Loan,
  MonthFlow,
} from './ledger.type';

const URL = '/api/capital/ledger';

@Service()
export class LedgerService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getSummary() {
    return httpResource<CapitalSummary>(() => `${URL}/summary`);
  }

  getMonth(period: () => Period) {
    return httpResource<MonthFlow>(() => ({ url: `${URL}/month`, params: { ...period() } }));
  }

  // File Excel tổng hợp của một tháng
  async export(period: Period): Promise<Blob> {
    const params = { ...period };
    return firstValueFrom(this.http.get(`${URL}/export`, { params, responseType: 'blob' }));
  }

  // `kind` trống là xem tất cả
  getEntries(kind: () => CapitalKind | '', page: () => number) {
    return httpResource<CapitalPage>(() => ({
      url: URL,
      params: { page: page(), ...(kind() && { kind: kind() }) },
    }));
  }

  getLoans() {
    return httpResource<Loan[]>(() => `${URL}/loans`, { defaultValue: [] });
  }

  // Trống khi đang ghi khoản mới
  getEntry(id: () => string | undefined) {
    return httpResource<CapitalInput>(() => id() && `${URL}/${id()}`);
  }

  // `file` là file Excel dạng base64. Xem trước thì chưa ghi gì
  async previewImport(file: string): Promise<ImportPreview> {
    return firstValueFrom(this.http.post<ImportPreview>(`${URL}/import/preview`, { file }));
  }

  // `rows` là số dòng trong file được chọn. Gửi lại không ghi trùng
  async saveImport(file: string, rows: readonly number[]): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/import`, { file, rows }));
  }

  async create(input: CapitalInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async update(id: string, input: CapitalInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}`, input));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
