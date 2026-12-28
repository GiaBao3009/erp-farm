import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Dashboard, History } from './dashboard.type';

@Service()
export class DashboardService {
  // Gọi trong lúc khởi tạo component
  getDashboard() {
    return httpResource<Dashboard>(() => '/api/overview/dashboard');
  }

  // Chỉ tải khi mở pop-up Lịch sử
  getHistory(isOpen: () => boolean) {
    return httpResource<History>(() => (isOpen() ? '/api/overview/dashboard/history' : undefined));
  }
}
