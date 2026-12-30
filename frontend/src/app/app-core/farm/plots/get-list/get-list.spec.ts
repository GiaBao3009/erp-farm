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
        lastLog: { kind: 'spraying', note: 'Xịt ngừa nấm', doneOn: '2026-12-28' },
        plots: [plot],
      },
    ]);

    expect(content).toContain('Đồi Bắc');
    expect(content).toContain('1,25 ha, trồng 6/2024');
    expect(content).toContain(VI.farm.enoughTrees);
    expect(content).toContain('Xịt ngừa nấm, 28/12');
    expect(content).toContain('Năm thứ 3');
    expect(content).toContain('2 năm 6 tháng');
    expect(content).toContain(VI.farm.notFarmed);
  });

  it('đồi chưa canh tác, chưa ghi gì thì không hiện ô số trống', async () => {
    const plot = {
      id: 'p',
      treeCount: null,
      plantingYear: null,
      plantingMonth: null,
      age: null,
      isActive: false,
    };
    const hill = { id: 'h', name: 'Đồi 5', areaHa: null, plots: [plot], missingTotal: 0 };
    const content = await render([{ ...hill, lastLog: null }]);

    expect(content).toContain(VI.farm.nothingPlanted);
    expect(content).not.toContain(VI.farm.treeCount);
  });

  it('chưa có đồi thì hiện hướng dẫn', async () => {
    expect(await render([])).toContain(VI.farm.emptyTitle);
  });
});
