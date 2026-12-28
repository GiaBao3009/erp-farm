// Loại việc trên đồi, dùng chung cho nhật ký canh tác, việc khoán và chấm công nhân sự
export type FarmLogKind =
  'fertilizing' | 'spraying' | 'watering' | 'pruning' | 'mowing' | 'flower_treatment' | 'other';

// Thứ tự hiện trong ô chọn
export const FARM_LOG_KINDS: readonly FarmLogKind[] = [
  'fertilizing',
  'spraying',
  'watering',
  'pruning',
  'mowing',
  'flower_treatment',
  'other',
];

// Việc có dùng thuốc nên hỏi số ngày cách ly
export function usesPesticide(kind: string): boolean {
  return kind === 'spraying' || kind === 'flower_treatment';
}

// Thuốc trị gì, mã trùng với máy chủ
export type PestCode =
  'caterpillar' | 'planthopper' | 'mite' | 'fungus' | 'thrips' | 'aphid' | 'other';

export const PEST_CODES: readonly PestCode[] = [
  'caterpillar',
  'planthopper',
  'mite',
  'fungus',
  'thrips',
  'aphid',
  'other',
];

export interface SupplyOption {
  id: string;
  name: string;
  category: 'fertilizer' | 'pesticide' | 'tool' | 'other';
  unit: string;
  quantity: string;
  quarantineDays: number | null;
  // Nhóm thuốc để xoay vòng: "IRAC 4A", "FRAC M03"
  moaGroups: string[];
  // null là chưa có ảnh
  photoAt: string | null;
}

// Vật tư dự kiến cho một việc, trừ kho khi xong
export interface PlannedSupply {
  supplyId: string;
  name: string;
  unit: string;
  quantity: string;
  moaGroups: string[];
  photoAt: string | null;
}

// Lần dùng thuốc gần nhất ở một đồi
export interface LastSpray {
  plotId: string;
  doneOn: string;
  moaGroups: string[];
}

// Các nhóm thuốc vừa chọn mà trùng với lần phun liền trước. Hy chốt 28/12/2026: chỉ nhắc, vẫn cho lưu.
// Nhóm UN là chưa rõ cách tác động, hai thuốc cùng ghi UN chưa chắc giống nhau nên không nhắc
export function repeatedGroups(
  chosen: readonly { moaGroups: readonly string[] }[],
  lastSprays: readonly LastSpray[],
): { doneOn: string; groups: string }[] {
  const groups = new Set(chosen.flatMap(({ moaGroups }) => moaGroups));
  // Nhiều đồi phun cùng ngày, cùng nhóm thì chỉ nhắc một lần
  const repeats = new Map<string, { doneOn: string; groups: string }>();
  for (const { doneOn, moaGroups } of lastSprays) {
    const same = moaGroups.filter((group) => groups.has(group) && !group.endsWith(' UN'));
    const text = same.join(', ');
    if (text) repeats.set(`${doneOn}|${text}`, { doneOn, groups: text });
  }
  return [...repeats.values()];
}

// Địa chỉ ảnh vật tư. Kèm giờ chụp để đổi ảnh thì trình duyệt không lấy ảnh cũ
export function supplyPhotoUrl(id: string, photoAt: string | null): string | null {
  return photoAt && `/api/warehouse/stock/supplies/${id}/photo?v=${encodeURIComponent(photoAt)}`;
}

export interface SupplyUse {
  supplyId: string;
  quantity: string;
}

// Vật tư đã dùng gửi lên máy chủ
export interface SuppliesUsed {
  supplies: SupplyUse[];
  quarantineDays: number | null;
}

// Máy chủ trả lời trước khi báo xong việc. `supplies` null là không phải hỏi, báo xong được luôn
export interface FinishQuestion {
  kind: FarmLogKind;
  supplies: SupplyOption[] | null;
  // Lượng dự kiến lúc giao việc, điền sẵn vào ô
  planned: PlannedSupply[];
  // Lần phun trước ở đồi này, việc của tất cả các đồi thì mỗi đồi một dòng
  lastSprays: LastSpray[];
}
