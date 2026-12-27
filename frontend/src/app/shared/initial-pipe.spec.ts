import { InitialPipe } from './initial-pipe';

describe('InitialPipe', () => {
  it('lấy chữ cái đầu của từ cuối trong tên', () => {
    const pipe = new InitialPipe();
    expect(pipe.transform('Nguyễn Văn đức ')).toBe('Đ');
    expect(pipe.transform('Tuấn')).toBe('T');
    expect(pipe.transform(undefined)).toBe('');
  });
});
