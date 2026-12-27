import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { GetList } from './get-list';

describe('GetList (Tiền khoán)', () => {
  it('chưa có việc thì hiện trạng thái rỗng, bấm lọc thì tải lại việc chưa có tiền', async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(GetList);
    const element = fixture.nativeElement as HTMLElement;
    const http = TestBed.inject(HttpTestingController);
    TestBed.tick();
    http.expectOne('/api/labor/work-orders?page=1').flush({ items: [], hasMore: false });
    await fixture.whenStable();
    expect(element.textContent).toContain(VI.workOrders.emptyTitle);

    const filter = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes(VI.workOrders.unpriced),
    );
    filter?.click();
    TestBed.tick();
    http.expectOne('/api/labor/work-orders?page=1&unpriced=true');
    expect(filter?.getAttribute('aria-pressed')).toBe('true');
  });
});
