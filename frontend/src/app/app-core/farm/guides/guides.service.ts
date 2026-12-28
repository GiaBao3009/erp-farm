import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Guide, GuideTaskInput, HillStageInput } from './guides.type';

const URL = '/api/farm/guides';

@Service()
export class GuidesService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component
  getGuide() {
    return httpResource<Guide>(() => URL);
  }

  async setStage(hillId: string, input: HillStageInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/hills/${hillId}`, input));
  }

  async saveTask(id: string | undefined, input: GuideTaskInput): Promise<void> {
    await firstValueFrom(
      id ? this.http.put(`${URL}/tasks/${id}`, input) : this.http.post(`${URL}/tasks`, input),
    );
  }

  async deleteTask(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/tasks/${id}`));
  }
}
