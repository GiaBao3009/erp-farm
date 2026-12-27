import { addDays, vnDate, vnTimeText, vnTimeToIso } from './vn-time';

describe('vn-time', () => {
  it('lùi, tới một ngày qua đầu tháng, đầu năm', () => {
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
    expect(addDays('2027-03-01', -1)).toBe('2027-02-28');
  });

  it('đổi ngày lúc 0 giờ Việt Nam, không theo giờ UTC', () => {
    expect(vnDate('2026-12-14T16:59:59Z')).toBe('2026-12-14');
    expect(vnDate('2026-12-14T17:00:00Z')).toBe('2026-12-15');
  });

  it('giờ nhập tay và giờ hiện ra khớp nhau', () => {
    const iso = vnTimeToIso('2026-12-14', '06:42');
    expect(iso).toBe('2026-12-13T23:42:00.000Z');
    expect(vnTimeText(iso)).toBe('06:42');
  });
});
