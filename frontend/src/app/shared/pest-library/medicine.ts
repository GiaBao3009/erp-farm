// "FRAC 4 + M03" gồm FRAC 4 và FRAC M03, "IRAC 6 + FRAC 40" gồm IRAC 6 và FRAC 40
export function groupCodes(group: string): string[] {
  let family = '';
  return group.split(' + ').map((part) => {
    const [first, second] = part.split(' ');
    if (second) family = first;
    return `${family} ${second ?? first}`;
  });
}

// Kho có đủ các nhóm này không. `inStock`: mỗi loại thuốc còn hàng một dòng
export function isInStock(group: string, inStock: readonly string[][]): boolean {
  return groupCodes(group).every((code) => inStock.some((codes) => codes.includes(code)));
}

// Trùng nhóm với lần phun trước. Nhóm UN là chưa rõ cách tác động nên không tính
export function isRepeated(group: string, lastGroups: readonly string[]): boolean {
  return groupCodes(group).some((code) => !code.endsWith(' UN') && lastGroups.includes(code));
}
