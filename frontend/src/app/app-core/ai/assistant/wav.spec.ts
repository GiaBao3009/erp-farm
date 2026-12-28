import { encodeWav, toBase64 } from './wav';

describe('encodeWav', () => {
  it('ghi đúng phần đầu file và giới hạn mẫu quá to', () => {
    const bytes = encodeWav(new Float32Array([0, 1, -2]), 16_000);
    const view = new DataView(bytes.buffer);
    const text = new TextDecoder().decode(bytes.subarray(0, 4));

    expect(text).toBe('RIFF');
    expect(bytes.length).toBe(44 + 6);
    expect(view.getUint32(24, true)).toBe(16_000);
    expect(view.getUint32(40, true)).toBe(6);
    expect([44, 46, 48].map((offset) => view.getInt16(offset, true))).toEqual([0, 32767, -32767]);
  });
});

describe('toBase64', () => {
  it('đổi được dữ liệu dài hơn một khúc', () => {
    const bytes = new Uint8Array(100_000).fill(65);
    expect(atob(toBase64(bytes))).toBe('A'.repeat(100_000));
  });
});
