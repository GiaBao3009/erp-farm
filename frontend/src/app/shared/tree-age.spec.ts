import { treeAgeText } from './tree-age';

describe('treeAgeText', () => {
  it('bỏ phần bằng 0, mới trồng thì nói dưới 1 tháng', () => {
    expect(treeAgeText({ yearNumber: 3, years: 2, months: 6 })).toBe('2 năm 6 tháng');
    expect(treeAgeText({ yearNumber: 3, years: 2, months: 0 })).toBe('2 năm');
    expect(treeAgeText({ yearNumber: 1, years: 0, months: 6 })).toBe('6 tháng');
    expect(treeAgeText({ yearNumber: 1, years: 0, months: 0 })).toBe('dưới 1 tháng');
  });
});
