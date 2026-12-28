import { repeatedGroups } from './farm-work';

const LAST = {
  plotId: 'plot-1',
  doneOn: '2026-12-20',
  moaGroups: ['IRAC 4A', 'FRAC 3', 'IRAC UN'],
};

describe('repeatedGroups', () => {
  it('chỉ báo nhóm trùng với lần phun trước, bỏ qua nhóm chưa rõ', () => {
    const chosen = [{ moaGroups: ['IRAC 4A', 'IRAC UN'] }, { moaGroups: ['IRAC 6'] }];
    // Hai đồi phun cùng ngày, cùng nhóm thì nhắc một lần
    expect(repeatedGroups(chosen, [LAST, { ...LAST, plotId: 'plot-2' }])).toEqual([
      { doneOn: '2026-12-20', groups: 'IRAC 4A' },
    ]);
  });

  it('chưa phun lần nào thì không báo', () => {
    expect(repeatedGroups([{ moaGroups: ['IRAC 4A'] }], [])).toEqual([]);
  });
});
