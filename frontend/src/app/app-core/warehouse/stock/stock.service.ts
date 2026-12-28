import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import {
  IssueInput,
  LabelReading,
  MoaIngredient,
  MovementPage,
  PlotOption,
  ReceiptInput,
  SaveSupplyInput,
  StockOverview,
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

  // Bảng nhóm thuốc, chỉ tải khi đang khai báo thuốc
  getMoaIngredients(isNeeded: () => boolean) {
    return httpResource<MoaIngredient[]>(
      () => (isNeeded() ? `${URL}/moa-ingredients` : undefined),
      { defaultValue: [] },
    );
  }

  readLabel(photo: string): Promise<LabelReading> {
    return firstValueFrom(this.http.post<LabelReading>('/api/ai/assistant/labels', { photo }));
  }

  async saveSupply(id: string | undefined, input: SaveSupplyInput): Promise<void> {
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
