import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { Main } from './main';

describe('Main', () => {
  it('người chỉ có quyền Tổng quan không thấy người làm và tiền khoán', async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(Main);
    const element = fixture.nativeElement as HTMLElement;
    const http = TestBed.inject(HttpTestingController);
    TestBed.tick();
    http.expectOne('/api/weather/forecast').flush(null);
    http.expectOne('/api/overview/dashboard').flush({
      date: '2026-12-27',
      hills: [{ id: 'hill-1', name: 'Đồi 1', mapNumber: 1, activePlotCount: 1 }],
      labor: null,
      payroll: null,
    });
    await fixture.whenStable();

    expect(element.querySelector('app-dashboard-farm-map')?.textContent).toContain('Đồi 1');
    expect(element.querySelectorAll('.stat')).toHaveLength(1);
    expect(element.querySelector('app-dashboard-people-donut')).toBeNull();
    expect(element.querySelector('app-dashboard-job-list')).toBeNull();
    expect(element.querySelector('app-dashboard-payroll-links')).toBeNull();
  });
});
