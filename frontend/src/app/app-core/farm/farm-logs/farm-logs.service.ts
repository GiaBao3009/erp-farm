import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { FarmLogInput, FarmLogOptions, FarmLogPage } from './farm-logs.type';

const URL = '/api/farm/farm-logs';

@Service()
export class FarmLogsService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  // `plotId` trống là xem mọi đồi
  getLogs(plotId: () => string, page: () => number) {
    return httpResource<FarmLogPage>(
      () => ({
        url: URL,
        params: { page: page(), ...(plotId() && { plotId: plotId() }) },
      }),
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  getOptions() {
    return httpResource<FarmLogOptions>(() => `${URL}/options`);
  }

  async create(input: FarmLogInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async cancel(id: string): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/cancellation`, null));
  }
}
