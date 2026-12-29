import { httpResource } from '@angular/common/http';
import { Service } from '@angular/core';

import { Period } from '../period';
import { CapitalSummary, Loan, MonthFlow } from './capital.type';

const URL = '/api/capital/ledger';

// Số liệu quỹ và nợ vay mà nhiều thẻ của Tài chính cùng cần. Gọi trong lúc khởi tạo component.
// `canView` là false thì không gọi: người chỉ có quyền Còn phải trả không xem được quỹ và nợ vay
@Service()
export class CapitalService {
  getSummary(canView: () => boolean = () => true) {
    return httpResource<CapitalSummary>(() => (canView() ? `${URL}/summary` : undefined));
  }

  getLoans(canView: () => boolean = () => true) {
    return httpResource<Loan[]>(() => (canView() ? `${URL}/loans` : undefined), {
      defaultValue: [],
    });
  }

  getMonth(period: () => Period) {
    return httpResource<MonthFlow>(() => ({ url: `${URL}/month`, params: { ...period() } }));
  }
}
