import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Health } from './menu.type';

@Service()
export class MenuService {
  // Gọi trong lúc khởi tạo component
  getHealth() {
    return httpResource<Health>(() => '/api/health');
  }
}
