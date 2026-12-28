import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Hill, HillInput, PlotInput, PlotsToday } from './plots.type';

const URL = '/api/farm/plots';

@Service()
export class PlotsService {
  private readonly http = inject(HttpClient);

  // Đồi kèm các lô của nó. Gọi trong lúc khởi tạo component
  getHills() {
    return httpResource<Hill[]>(() => URL, { defaultValue: [] });
  }

  // Hôm nay ai đang làm gì ở từng lô
  getToday() {
    return httpResource<PlotsToday>(() => `${URL}/today`);
  }

  async savePlot(id: string | undefined, input: PlotInput): Promise<void> {
    await firstValueFrom(id ? this.http.put(`${URL}/${id}`, input) : this.http.post(URL, input));
  }

  async deletePlot(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
  }

  async saveHill(id: string | undefined, input: HillInput): Promise<void> {
    await firstValueFrom(
      id ? this.http.put(`${URL}/hills/${id}`, input) : this.http.post(`${URL}/hills`, input),
    );
  }

  async deleteHill(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/hills/${id}`));
  }
}
