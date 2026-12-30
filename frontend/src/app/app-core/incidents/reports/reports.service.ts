import { HttpClient, httpResource } from '@angular/common/http';
import { inject, Service } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { OpenIncidentsService } from '~/shared/open-incidents/open-incidents.service';

import { IncidentInput, IncidentPage, PlotOption, ResolutionInput } from './reports.type';

const URL = '/api/incidents/reports';

export function incidentPhotoUrl(id: string): string {
  return `${URL}/${id}/photo`;
}

@Service()
export class ReportsService {
  private readonly http = inject(HttpClient);
  private readonly openIncidents = inject(OpenIncidentsService);

  // Các hàm get... gọi trong lúc khởi tạo component
  getIncidents(isResolved: () => boolean, page: () => number) {
    return httpResource<IncidentPage>(
      () => ({ url: URL, params: { page: page(), isResolved: isResolved() } }),
      { defaultValue: { items: [], hasMore: false } },
    );
  }

  getPlots() {
    return httpResource<PlotOption[]>(() => `${URL}/plots`, { defaultValue: [] });
  }

  async create(input: IncidentInput): Promise<void> {
    await firstValueFrom(this.http.post(URL, input));
    this.openIncidents.reload();
  }

  async resolve(id: string, input: ResolutionInput): Promise<void> {
    await firstValueFrom(this.http.put(`${URL}/${id}/resolution`, input));
    this.openIncidents.reload();
  }

  async remove(id: string): Promise<void> {
    await firstValueFrom(this.http.delete(`${URL}/${id}`));
    this.openIncidents.reload();
  }
}
