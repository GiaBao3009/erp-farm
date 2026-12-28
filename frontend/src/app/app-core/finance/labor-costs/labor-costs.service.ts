import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Period } from '~/shared/period';

import { WorkerReport } from './labor-costs.type';

@Service()
export class LaborCostsService {
  // Gọi trong lúc khởi tạo component
  getReports(period: () => Period) {
    return httpResource<WorkerReport[]>(() => ({
      url: '/api/finance/labor-costs',
      params: { ...period() },
    }));
  }
}
