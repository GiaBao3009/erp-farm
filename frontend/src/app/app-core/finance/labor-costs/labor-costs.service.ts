import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Period } from '~/shared/period';

import { LaborReport } from './labor-costs.type';

@Service()
export class LaborCostsService {
  // Gọi trong lúc khởi tạo component
  getReport(period: () => Period) {
    return httpResource<LaborReport>(() => ({
      url: '/api/finance/labor-costs',
      params: { ...period() },
    }));
  }
}
