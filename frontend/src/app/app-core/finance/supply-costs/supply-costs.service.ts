import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Period } from '~/shared/period';

import { SupplyReport } from './supply-costs.type';

@Service()
export class SupplyCostsService {
  // Gọi trong lúc khởi tạo component
  getReport(period: () => Period) {
    return httpResource<SupplyReport>(() => ({
      url: '/api/finance/supply-costs',
      params: { ...period() },
    }));
  }
}
