import { skyText } from './sky-text';

describe('skyText', () => {
  it('đổi mã trời sang chữ', () => {
    expect(skyText('partlycloudy_night')).toBe('Có mây');
    expect(skyText('lightrainshowers_day')).toBe('Mưa nhỏ');
    expect(skyText('rain')).toBe('Mưa');
    expect(skyText('heavyrainandthunder')).toBe('Dông');
    expect(skyText('ma-la')).toBe('');
  });
});
