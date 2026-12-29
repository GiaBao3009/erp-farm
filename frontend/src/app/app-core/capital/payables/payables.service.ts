import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { PayableInput, PayableList, PaymentInput } from './payables.type';

const URL = '/api/capital/payables';

@Service()
export class PayablesService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component. Vườn nhỏ nên lấy hết một lần
  getPayables() {
    return httpResource<PayableList>(() => URL);
  }

  async create(input: PayableInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
  }

  async update(id: string, input: PayableInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}`, input));
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }

  async pay(id: string, input: PaymentInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/${id}/payments`, input));
  }
}
