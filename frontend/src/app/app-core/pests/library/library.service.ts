import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { PestSuccess } from '~/shared/pest-library/library.type';

@Service()
export class LibraryService {
  // Những lần vườn xử lý có kết quả, ghi ở Sâu bệnh. Gọi trong lúc khởi tạo component
  getSuccesses() {
    return httpResource<PestSuccess[]>(() => '/api/pests/diagnoses/successes', {
      defaultValue: [],
    });
  }
}
