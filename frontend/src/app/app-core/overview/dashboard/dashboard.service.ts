import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Dashboard } from './dashboard.type';

@Service()
export class DashboardService {
  // Gọi trong lúc khởi tạo component
  getDashboard() {
    return httpResource<Dashboard>(() => '/api/overview/dashboard');
  }
}
