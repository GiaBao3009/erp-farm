import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

interface Health {
  status: 'ok';
}

@Service()
export class HealthService {
  // Gọi trong lúc khởi tạo component
  getHealth() {
    return httpResource<Health>(() => '/api/health');
  }
}
