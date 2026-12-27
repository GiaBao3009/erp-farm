import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import {
  IssueInput,
  MovementPage,
  PlotOption,
  ReceiptInput,
  StockOverview,
  SupplyInput,
} from './stock.type';

const URL = '/api/warehouse/stock';

@Service()
export class StockService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getStock() {
    return httpResource<StockOverview>(() => URL);
  }

  getPlots() {
    return httpResource<PlotOption[]>(() => `${URL}/plots`, { defaultValue: [] });
  }

  getMovements(page: () => number) {
    return httpResource<MovementPage>(
      () => ({ url: `${URL}/movements`, params: { page: page() } }),
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  async saveSupply(id: string | undefined, input: SupplyInput): Promise<void> {
    await firstValueFrom(
      id ? this.http.put(`${URL}/supplies/${id}`, input) : this.http.post(`${URL}/supplies`, input),
    );
  }

  async deleteSupply(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/supplies/${id}`));
  }

  async receive(input: ReceiptInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/receipts`, input));
  }

  async issue(input: IssueInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/issues`, input));
  }

  async reverse(movementId: string): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/movements/${movementId}/reversal`, null));
  }
}
