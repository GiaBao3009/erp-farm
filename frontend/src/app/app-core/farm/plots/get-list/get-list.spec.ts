import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { Hill } from '../plots.type';
import { GetList } from './get-list';

describe('GetList (Các đồi)', () => {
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

  it('hiện số liệu của đồi và nhãn chưa canh tác', async () => {
    const plot = {
      id: 'p',
      treeCount: 0,
      plantingYear: 2024,
      plantingMonth: 6,
      age: { yearNumber: 3, years: 2, months: 6 },
      isActive: false,
    };
    const content = await render([
      {
        id: 'h',
        name: 'Đồi Bắc',
        areaHa: '1.250',
        missingTotal: 0,
        plots: [plot],
      },
    ]);

    expect(content).toContain('Đồi Bắc');
    expect(content).toContain('1,25 ha');
    expect(content).toContain('0 cây');
    expect(content).toContain('6/2024');
    expect(content).toContain('Năm thứ 3');
    expect(content).toContain('2 năm 6 tháng');
    expect(content).toContain(VI.farm.notFarmed);
  });

  it('chưa đo thì báo chưa có diện tích', async () => {
    const hill = { id: 'h', name: 'Đồi Bắc', areaHa: null, plots: [], missingTotal: 0 };

    expect(await render([hill])).toContain(VI.farm.unknown);
  });

  it('chưa có đồi thì hiện hướng dẫn', async () => {
    expect(await render([])).toContain(VI.farm.emptyTitle);
  });
});
