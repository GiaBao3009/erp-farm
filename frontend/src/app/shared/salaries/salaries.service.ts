import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { asScreen } from '~/shared/screen-code';

import { PayInput, RateInput, SalaryReport } from './salaries.type';

const URL = '/api/labor/salaries';
// Thẻ Tiền công cũng gọi, nên luôn ghi rõ là mục Lương
const headers = asScreen('labor.salaries');

@Service()
export class SalariesService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component. `month` là một ngày bất kỳ trong tháng
  getReport(month: () => string) {
    return httpResource<SalaryReport>(() => ({ url: URL, params: { month: month() }, headers }));
  }

  async setRate(staffId: string, input: RateInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${staffId}/rate`, input, { headers }));
  }

  async pay(staffId: string, input: PayInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${staffId}/payment`, input, { headers }));
  }

  async cancelPayment(staffId: string, month: string): Promise<void> {
    const options = { params: { month }, headers };
    await firstValueFrom(this.http.delete(`${URL}/${staffId}/payment`, options));
  }
}
