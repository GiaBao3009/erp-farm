import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { Hill } from '../plots.type';
import { GetList } from './get-list';

describe('GetList (Đồi và lô)', () => {
  async function render(hills: Hill[]): Promise<string> {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting(), provideRouter([])],
    });
    const fixture = TestBed.createComponent(GetList);
    TestBed.tick();
    const http = TestBed.inject(HttpTestingController);
    http.expectOne('/api/farm/plots').flush(hills);
    http.expectOne('/api/farm/plots/today').flush({ workers: [], staff: [] });
    await fixture.whenStable();
    return (fixture.nativeElement as HTMLElement).textContent ?? '';
  }

  it('hiện đồi, lô và nhãn lô đã ẩn', async () => {
    const plot = { hillId: 'h', areaHa: '1.250', treeCount: 0, plantingYear: 2024 };
    const content = await render([
      {
        id: 'h',
        name: 'Đồi Bắc',
        areaHa: null,
        plots: [{ ...plot, id: 'p', name: 'Lô A', isActive: false }],
      },
    ]);

    expect(content).toContain('Đồi Bắc');
    expect(content).toContain(VI.farm.areaUnknown);
    expect(content).toContain('1,25 ha');
    expect(content).toContain('0 cây');
    expect(content).toContain(VI.farm.hidden);
  });

  it('chưa có đồi thì hiện hướng dẫn', async () => {
    expect(await render([])).toContain(VI.farm.emptyTitle);
  });
});
