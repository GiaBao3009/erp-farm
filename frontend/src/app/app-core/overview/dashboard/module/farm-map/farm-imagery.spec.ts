import { imageryTiles } from './farm-imagery';

describe('imageryTiles', () => {
  // Tọa độ giả
  const tiles = imageryTiles({ latitude: 10.5, longitude: 106.25 }, 'khóa giả');

  it('phủ vừa khung bản đồ, không tải cả vùng', () => {
    expect(tiles.length).toBeGreaterThan(15);
    expect(tiles.length).toBeLessThan(45);
  });

  it('có ô chứa đúng vị trí vườn', () => {
    const farm = tiles.filter(({ x, y }) => x <= 0 && x > -256 && y <= 0 && y > -256);

    // 10,5 độ Bắc, 106,25 độ Đông ở mức 18
    expect(farm.map(({ url }) => url)).toEqual([
      expect.stringMatching(/\/tile\/18\/123382\/208440\?token=kh%C3%B3a%20gi%E1%BA%A3$/),
    ]);
  });
});
