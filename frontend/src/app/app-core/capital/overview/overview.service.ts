import { HttpClient } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Period } from '~/shared/period';

@Service()
export class OverviewService {
  private readonly http = inject(HttpClient);

  // File Excel tổng hợp của một tháng
  async export(period: Period): Promise<Blob> {
    const params = { ...period };
    return firstValueFrom(
      this.http.get('/api/capital/ledger/export', { params, responseType: 'blob' }),
    );
  }
}
