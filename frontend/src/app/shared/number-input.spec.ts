import {
  DECIMAL_PATTERN,
  decimalInputText,
  MONEY_PATTERN,
  moneyInputText,
  parseDecimal,
  parseMoney,
} from './number-input';

describe('number-input', () => {
  it('đọc tiền có hoặc không có dấu chấm', () => {
    for (const text of ['6000000', '6.000.000', '6 000 000']) {
      expect(MONEY_PATTERN.test(text)).toBe(true);
      expect(parseMoney(text)).toBe('6000000');
    }
  });

  it('không nhận tiền viết tắt hoặc dễ hiểu nhầm', () => {
    for (const text of ['6tr', '1.5', '6,5', '60.00.000', '-5']) {
      expect(MONEY_PATTERN.test(text)).toBe(false);
    }
  });

  it('đọc khối lượng có số lẻ', () => {
    for (const [text, value] of [
      ['1500', '1500'],
      ['0,35', '0.35'],
      ['0.35', '0.35'],
      ['0.125', '0.125'],
    ]) {
      expect(DECIMAL_PATTERN.test(text)).toBe(true);
      expect(parseDecimal(text)).toBe(value);
    }
  });

  it('không nhận 1.500 vì có thể là 1500 hoặc 1,5', () => {
    expect(DECIMAL_PATTERN.test('1.500')).toBe(false);
  });

  it('số từ BE đưa vào ô nhập rồi đọc lại vẫn đúng', () => {
    expect(moneyInputText('6000000.00')).toBe('6.000.000');
    expect(parseMoney(moneyInputText('6000000.00'))).toBe('6000000');
    expect(decimalInputText('1500.000')).toBe('1500');
    expect(decimalInputText('0.350')).toBe('0,35');
    expect(DECIMAL_PATTERN.test(decimalInputText('12.125'))).toBe(true);
  });
});
