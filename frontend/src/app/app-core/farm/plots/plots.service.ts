import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Hill, HillInput, PlotsToday, TreeBook, TreeChangeInput } from './plots.type';

const URL = '/api/farm/plots';

export function treePhotoUrl(id: string): string {
  return `${URL}/tree-changes/${id}/photo`;
}

@Service()
export class PlotsService {
  private readonly http = inject(HttpClient);

  // Mọi đồi. Gọi trong lúc khởi tạo component
  getHills() {
    return httpResource<Hill[]>(() => URL, { defaultValue: [] });
  }

  // Hôm nay ai đang làm gì ở từng đồi
  getToday() {
    return httpResource<PlotsToday>(() => `${URL}/today`);
  }

  // Sổ cây của một đồi
  getTrees(plotId: () => string) {
    return httpResource<TreeBook>(() => `${URL}/${plotId()}/trees`);
  }

  async addTreeChange(input: TreeChangeInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/tree-changes`, input));
  }

  async removeTreeChange(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/tree-changes/${id}`));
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
