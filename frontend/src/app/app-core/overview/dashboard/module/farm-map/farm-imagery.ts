import { FarmLocation } from '../../dashboard.type';
import { MAP_HEIGHT, MAP_WIDTH } from './farm-shapes';

// Ảnh vệ tinh Esri World Imagery, chia thành nhiều ô vuông. Mức 18 là mức rõ nhất ở vùng vườn
const TILE_URL =
  'https://ibasemaps-api.arcgis.com/arcgis/rest/services/World_Imagery/MapServer/tile';
const ZOOM = 18;
const TILE_SIZE = 256;

// Xoay ảnh nửa vòng và thu nhỏ cho khớp ranh đồi trong farm-shapes.ts: x' = SCALE*x + E, y' = SCALE*y + F.
// Gốc tọa độ của ảnh là vị trí vườn trong .env, nên ở đây không có tọa độ thật.
// Đã canh theo hơn 300 điểm trùng giữa ảnh Esri và ảnh Hy khoanh ngày 29/12/2026
const SCALE = -0.7985;
const [E, F] = [559.1, 416.9];

export const IMAGERY_TRANSFORM = `matrix(${SCALE} 0 0 ${SCALE} ${E} ${F})`;
// Rộng hơn một chút để không hở vạch giữa các ô
export const IMAGERY_TILE_SIZE = TILE_SIZE + 1;

export interface ImageryTile {
  url: string;
  x: number;
  y: number;
}

// Các ô ảnh phủ kín khung bản đồ, vị trí tính từ chỗ vườn
export function imageryTiles(location: FarmLocation, key: string): ImageryTile[] {
  // Bước 1: Vị trí vườn trên ảnh cả thế giới, tính bằng điểm ảnh (phép chiếu Web Mercator)
  const world = TILE_SIZE * 2 ** ZOOM;
  const latitude = (location.latitude * Math.PI) / 180;
  const farmX = ((location.longitude + 180) / 360) * world;
  const farmY = ((1 - Math.asinh(Math.tan(latitude)) / Math.PI) / 2) * world;

  // Bước 2: Khung bản đồ nằm ở đâu trên ảnh. SCALE âm nên mép phải của khung là mép trái của ảnh
  const columns = tileRange(farmX + (MAP_WIDTH - E) / SCALE, farmX - E / SCALE);
  const rows = tileRange(farmY + (MAP_HEIGHT - F) / SCALE, farmY - F / SCALE);

  // Bước 3: Lấy các ô phủ kín khung
  return rows.flatMap((row) =>
    columns.map((column) => ({
      url: `${TILE_URL}/${ZOOM}/${row}/${column}?token=${encodeURIComponent(key)}`,
      x: column * TILE_SIZE - farmX,
      y: row * TILE_SIZE - farmY,
    })),
  );
}

function tileRange(from: number, to: number): number[] {
  const first = Math.floor(from / TILE_SIZE);
  const last = Math.floor(to / TILE_SIZE);
  return Array.from({ length: last - first + 1 }, (_, index) => first + index);
}
