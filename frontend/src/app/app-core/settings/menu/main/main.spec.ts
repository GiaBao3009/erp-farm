import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { Main } from './main';

describe('Main (Cài đặt)', () => {
  async function render(respond: (http: HttpTestingController) => void) {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(Main);
    TestBed.tick();
    respond(TestBed.inject(HttpTestingController));
    await fixture.whenStable();
    return (fixture.nativeElement as HTMLElement).querySelector('[role=status]')?.textContent;
  }

  it('báo đã kết nối khi máy chủ trả ok', async () => {
    const status = await render((http) => http.expectOne('/api/health').flush({ status: 'ok' }));

    expect(status).toContain(VI.settings.server.connected);
  });

  it('báo mất kết nối khi máy chủ lỗi', async () => {
    const status = await render((http) =>
      http.expectOne('/api/health').flush(null, { status: 500, statusText: 'Lỗi' }),
    );

    expect(status).toContain(VI.settings.server.disconnected);
  });
});
