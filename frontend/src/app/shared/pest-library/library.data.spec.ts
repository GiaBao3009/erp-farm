import { LIBRARY, LIBRARY_PARTS } from './library.data';

describe('LIBRARY', () => {
  it('mã không trùng, chỗ bị bệnh có trong bộ lọc', () => {
    expect(new Set(LIBRARY.map((entry) => entry.id)).size).toBe(LIBRARY.length);
    const parts = LIBRARY_PARTS.map((item) => item.part);
    for (const entry of LIBRARY) {
      expect(entry.parts.length).toBeGreaterThan(0);
      expect(entry.parts.every((part) => parts.includes(part))).toBe(true);
    }
  });

  it('mục nào cũng có dấu hiệu, nguồn, và cách chữa hoặc lời dặn', () => {
    for (const entry of LIBRARY) {
      expect(entry.signs.length).toBeGreaterThan(0);
      expect(entry.source).not.toBe('');
      expect(!!entry.cure).not.toBe(!!entry.advice);
    }
  });

  it('nhóm thuốc chỉ ghi mã IRAC, FRAC, không ghi tên thuốc hay liều', () => {
    const groups = LIBRARY.flatMap((entry) => entry.cure?.groups ?? []);
    expect(
      groups.every((group) =>
        /^(IRAC|FRAC) [A-Z]?\d+[A-Z]?( \+ ((IRAC|FRAC) )?[A-Z]?\d+[A-Z]?)?$/.test(group),
      ),
    ).toBe(true);
    expect(JSON.stringify(LIBRARY)).not.toMatch(
      /mancozeb|metalaxyl|abamectin|fosetyl|\d+ ?(ml|g|kg|lít)\b/i,
    );
  });

  it('đủ 23 mục, mục nào chưa có ảnh thì có chỗ xem ảnh', () => {
    expect(LIBRARY).toHaveLength(23);
    for (const entry of LIBRARY) expect(entry.photos.length > 0).not.toBe(!!entry.reference);
  });

  it('ảnh nào cũng ghi tác giả, giấy phép và link gốc', () => {
    for (const photo of LIBRARY.flatMap((entry) => entry.photos)) {
      expect(photo.credit.author).toContain('CC BY');
      expect(photo.credit.url).toMatch(/^https:/);
    }
  });
});
