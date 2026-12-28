import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Period } from '~/shared/period';

import { ExpenseInput, ExpensePage, ExpenseSummary } from './expenses.type';

const URL = '/api/finance/expenses';

@Service()
export class ExpensesService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getSummary(period: () => Period) {
    return httpResource<ExpenseSummary>(() => ({
      url: `${URL}/summary`,
      params: { ...period() },
    }));
  }

  getExpenses(period: () => Period, page: () => number) {
    return httpResource<ExpensePage>(() => ({
      url: URL,
      params: { ...period(), page: page() },
    }));
  }

  async create(input: ExpenseInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }
}
