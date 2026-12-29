import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { PayInput, RateInput, SalaryReport } from './salaries.type';

const URL = '/api/labor/salaries';

@Service()
export class SalariesService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component. `month` là một ngày bất kỳ trong tháng
  getReport(month: () => string) {
    return httpResource<SalaryReport>(() => ({ url: URL, params: { month: month() } }));
  }

  async setRate(staffId: string, input: RateInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${staffId}/rate`, input));
  }

  async pay(staffId: string, input: PayInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${staffId}/payment`, input));
  }

  async cancelPayment(staffId: string, month: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${staffId}/payment`, { params: { month } }));
  }
}
