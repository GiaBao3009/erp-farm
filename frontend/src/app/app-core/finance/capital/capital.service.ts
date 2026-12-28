import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { CapitalInput, CapitalKind, CapitalPage, CapitalSummary } from './capital.type';

const URL = '/api/finance/capital';

@Service()
export class CapitalService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getSummary() {
    return httpResource<CapitalSummary>(() => `${URL}/summary`);
  }

  // `kind` trống là xem tất cả
  getEntries(kind: () => CapitalKind | '', page: () => number) {
    return httpResource<CapitalPage>(() => ({
      url: URL,
      params: { page: page(), ...(kind() && { kind: kind() }) },
    }));
  }

  async create(input: CapitalInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
