import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { Main } from './main';

describe('Main', () => {
  it('chưa có tọa độ thì báo chưa có vị trí vườn', async () => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(Main);
    const element = fixture.nativeElement as HTMLElement;
    const http = TestBed.inject(HttpTestingController);
    TestBed.tick();
    http.expectOne('/api/weather/forecast').flush(null);
    await fixture.whenStable();

    expect(element.textContent).toContain('Chưa có vị trí vườn');
  });
});
