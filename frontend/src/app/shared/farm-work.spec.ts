import { repeatedGroups } from './farm-work';

const LAST = {
  plotId: 'plot-1',
  doneOn: '2026-12-20',
  moaGroups: ['IRAC 4A', 'FRAC 3', 'IRAC UN'],
};

describe('repeatedGroups', () => {
  it('chỉ báo nhóm trùng với lần phun trước, bỏ qua nhóm chưa rõ', () => {
    const chosen = [{ moaGroups: ['IRAC 4A', 'IRAC UN'] }, { moaGroups: ['IRAC 6'] }];
    expect(repeatedGroups(chosen, LAST)).toEqual(['IRAC 4A']);
  });

  it('chưa phun lần nào thì không báo', () => {
    expect(repeatedGroups([{ moaGroups: ['IRAC 4A'] }], null)).toEqual([]);
  });
});
