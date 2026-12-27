import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import {
  PricingInput,
  StatusInput,
  WorkOrderDetail,
  WorkOrderFilter,
  WorkOrderPage,
} from './work-orders.type';

const URL = '/api/labor/work-orders';

@Service()
export class WorkOrdersService {
  private readonly http = inject(HttpClient);

  // Các hàm get... gọi trong lúc khởi tạo component
  getOrders(query: () => { page: number; filter: WorkOrderFilter }) {
    return httpResource<WorkOrderPage>(
      () => {
        const { page, filter } = query();
        return { url: URL, params: { page, ...filter } };
      },
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  getOrder(id: () => string) {
    return httpResource<WorkOrderDetail>(() => `${URL}/${id()}`);
  }

  async setPricing(id: string, input: PricingInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/pricing`, input));
  }

  async changeStatus(id: string, input: StatusInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/status`, input));
  }
}
