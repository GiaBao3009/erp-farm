import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { FinishQuestion } from '~/shared/farm-work';

import {
  PaymentInput,
  PricingInput,
  StatusInput,
  Wages,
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

  getWages() {
    return httpResource<Wages>(() => `${URL}/wages`);
  }

  getOrder(id: () => string) {
    return httpResource<WorkOrderDetail>(() => `${URL}/${id()}`);
  }

  async setPricing(id: string, input: PricingInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/pricing`, input));
  }

  // Trả một phần hoặc ứng trước
  async pay(id: string, input: PaymentInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/payments`, input));
  }

  async removePayment(id: string, paymentId: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}/payments/${paymentId}`));
  }

  // Hỏi máy chủ có phải nhập phân thuốc đã dùng trước khi báo xong không
  async askFinish(id: string): Promise<FinishQuestion> {
    return firstValueFrom(this.http.get<FinishQuestion>(`${URL}/${id}/finish-question`));
  }

  async changeStatus(id: string, input: StatusInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/status`, input));
  }
}
