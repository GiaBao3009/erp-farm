import { isSameDisease } from './find-entry';
import { groupCodes, isInStock, isRepeated } from './medicine';

describe('nhóm thuốc', () => {
  it('tách nhóm ghép thành từng mã', () => {
    expect(groupCodes('FRAC P07')).toEqual(['FRAC P07']);
    expect(groupCodes('FRAC 4 + M03')).toEqual(['FRAC 4', 'FRAC M03']);
    expect(groupCodes('IRAC 6 + FRAC 40')).toEqual(['IRAC 6', 'FRAC 40']);
  });

  it('Kho có khi đủ mọi nhóm, kể cả nằm ở hai loại thuốc', () => {
    expect(isInStock('FRAC 4 + M03', [['FRAC 4'], ['FRAC M03']])).toBe(true);
    expect(isInStock('FRAC 4 + M03', [['FRAC 4']])).toBe(false);
    expect(isInStock('FRAC 4', [])).toBe(false);
  });

  it('trùng lần phun trước khi có một nhóm giống', () => {
    expect(isRepeated('FRAC 4 + M03', ['FRAC M03'])).toBe(true);
    expect(isRepeated('FRAC 40', ['FRAC 4'])).toBe(false);
  });

  it('tên bệnh không phân biệt chữ hoa, chữ thường', () => {
    expect(isSameDisease(' ĐỐM rong ', 'Đốm rong')).toBe(true);
  });
});
