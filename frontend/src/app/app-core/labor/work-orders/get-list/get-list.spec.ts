import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { GetList } from './get-list';

const URL = '/api/labor/work-orders';
const WAGES = {
  dueTotal: '0',
  jobs: { dueAmount: '0', dueCount: 0, lateCount: 0, unpricedCount: 2, doingCount: 1 },
  salaryDueAmount: null,
  salaries: null,
  paidThisMonth: '0',
};

describe('GetList (Tiền công)', () => {
  it('mở ra là việc cần trả, bấm lọc thì tải việc chưa có giá, không có quyền lương thì không nhắc lương', async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(GetList);
    const element = fixture.nativeElement as HTMLElement;
    const http = TestBed.inject(HttpTestingController);
    TestBed.tick();
    http.expectOne(`${URL}?page=1&status=done&priced=true`).flush({ items: [], hasMore: false });
    http.expectOne(`${URL}/wages`).flush(WAGES);
    await fixture.whenStable();
    expect(element.textContent).toContain(VI.workOrders.empty);
    expect(element.textContent).not.toContain(VI.workOrders.salariesPart);

    const filter = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes(`${VI.workOrders.filters.unpriced} (2)`),
    );
    filter?.click();
    TestBed.tick();
    http.expectOne(`${URL}?page=1&unpriced=true`);
    expect(filter?.getAttribute('aria-pressed')).toBe('true');
  });
});
