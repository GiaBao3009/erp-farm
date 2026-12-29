import { DayItem } from './attendance.type';
import { countText, jobViews } from './attendance.view';

const TODAY = '2026-12-30';

function job(values: Partial<DayItem>): DayItem {
  return {
    id: 'work-1',
    workerName: 'An',
    taskName: 'Cắt cỏ',
    taskKind: 'mowing',
    plotId: 'plot-1',
    hillName: 'Đồi 1',
    startDate: '2026-12-29',
    endDate: '2026-12-31',
    status: 'in_progress',
    isLate: false,
    startedOn: null,
    note: '',
    photoId: null,
    supplies: [],
    ...values,
  };
}

describe('jobViews', () => {
  it('quá hạn lên đầu, nói rõ quá mấy ngày, đang ở ngày thứ mấy', () => {
    const views = jobViews(
      [
        job({ id: 'done', status: 'done', endDate: '2026-12-28', startDate: '2026-12-26' }),
        job({ id: 'working', startedOn: '2026-12-29' }),
        job({ id: 'waiting' }),
        job({
          id: 'late',
          startDate: '2026-12-26',
          endDate: '2026-12-28',
          startedOn: '2026-12-26',
        }),
      ],
      TODAY,
    );

    expect(views.map(({ item, tag, term }) => [item.id, tag, term])).toEqual([
      ['late', 'Quá hạn 2 ngày', '26/12 đến 28/12 (3 ngày). Chưa xong'],
      ['waiting', 'Chưa vào làm', '29/12 đến 31/12 (3 ngày). Hẹn vào làm 29/12, trễ 1 ngày'],
      ['working', 'Đang làm', '29/12 đến 31/12 (3 ngày). Hôm nay là ngày 2/3'],
      ['done', 'Đã xong', '26/12 đến 28/12 (3 ngày). Xong trễ 2 ngày'],
    ]);
    expect(countText(views)).toBe('1 quá hạn, 1 chưa vào làm, 1 đang làm, 1 xong hôm nay');
  });

  it('chưa tới ngày hẹn hoặc xong trước hạn thì không báo trễ', () => {
    const [early, done] = jobViews(
      [
        job({ startDate: '2027-01-02', endDate: '2027-01-02' }),
        job({ id: 'work-2', status: 'done' }),
      ],
      TODAY,
    );

    expect([early.term, early.badge]).toEqual(['02/01 (1 ngày)', 'badge--neutral']);
    expect(done.term).toBe('29/12 đến 31/12 (3 ngày). Xong đúng hạn');
  });
});
