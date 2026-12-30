import { LIBRARY } from './library.data';
import { LibraryEntry, PestSuccess } from './library.type';

// Tên bệnh do người ở vườn gõ nên không phân biệt chữ hoa, chữ thường
export function isSameDisease(left: string, right: string): boolean {
  return left.trim().toLocaleLowerCase('vi') === right.trim().toLocaleLowerCase('vi');
}

// Mục trong Thư viện của một bệnh, tài liệu không có thì trả về undefined
export function findEntry(disease: string): LibraryEntry | undefined {
  return LIBRARY.find((entry) => isSameDisease(entry.name, disease));
}

export function successesOf(successes: readonly PestSuccess[], disease: string): PestSuccess[] {
  return successes.filter((success) => isSameDisease(success.disease, disease));
}
