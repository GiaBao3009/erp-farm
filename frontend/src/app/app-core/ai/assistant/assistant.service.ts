import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Answer, AskInput, AssistantOptions, BillInput } from './assistant.type';

const URL = '/api/ai/assistant';

@Service()
export class AssistantService {
  private readonly http = inject(HttpClient);

  // Gọi trong lúc khởi tạo component
  getOptions() {
    return httpResource<AssistantOptions>(() => `${URL}/options`);
  }

  // Chỉ hỏi AI, máy chủ không lưu gì
  ask(input: AskInput): Promise<Answer> {
    return firstValueFrom(this.http.post<Answer>(`${URL}/drafts`, input));
  }

  async saveBill(input: BillInput): Promise<void> {
    await firstValueFrom(this.http.post(`${URL}/bills`, input));
  }
}
