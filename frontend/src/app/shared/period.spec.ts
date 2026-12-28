import { movePeriod, periodLabel, periodOf } from './period';

describe('period', () => {
  it('lấy đúng ngày đầu và ngày cuối', () => {
    expect(periodOf('day', '2026-12-28')).toEqual({ from: '2026-12-28', to: '2026-12-28' });
    expect(periodOf('month', '2028-02-10')).toEqual({ from: '2028-02-01', to: '2028-02-29' });
    expect(periodOf('year', '2026-12-28')).toEqual({ from: '2026-01-01', to: '2026-12-31' });
  });

  it('lùi, tới qua tháng và năm', () => {
    expect(movePeriod('day', '2027-01-01', -1)).toBe('2026-12-31');
    expect(movePeriod('month', '2026-01-31', 1)).toBe('2026-02-01');
    expect(movePeriod('month', '2026-01-31', -1)).toBe('2025-12-01');
    expect(movePeriod('year', '2026-12-28', 1)).toBe('2027-01-01');
  });

  it('hiện tên kỳ', () => {
    expect(periodLabel('day', '2026-12-28')).toBe('28/12/2026');
    expect(periodLabel('month', '2026-12-28')).toBe('Tháng 12/2026');
    expect(periodLabel('year', '2026-12-28')).toBe('Năm 2026');
  });
});
