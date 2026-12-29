import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Period } from '~/shared/period';

import { BookFilter, BookPage, CapitalInput, ImportPreview } from './ledger.type';

const URL = '/api/capital/ledger';
const PAGE_SIZE = 50;

@Service()
export class LedgerService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component. Bộ lọc trống là xem tất cả
  getBook(period: () => Period, filter: () => BookFilter, page: () => number) {
    return httpResource<BookPage>(() => {
      const { direction, kind } = filter();
      return {
        url: URL,
        params: {
          ...period(),
          ...(direction && { direction }),
          ...(kind && { kind }),
          page: page(),
          pageSize: PAGE_SIZE,
        },
      };
    });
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
