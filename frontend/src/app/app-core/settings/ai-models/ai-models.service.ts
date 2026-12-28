import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { AiSettings, AiTask } from './ai-models.type';

const URL = '/api/settings/ai-models';

@Service()
export class AiModelsService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component
  getSettings() {
    return httpResource<AiSettings>(() => URL);
  }

  async update(task: AiTask, model: string): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${task}`, { model }));
  }
}
