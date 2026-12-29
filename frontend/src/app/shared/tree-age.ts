import { VI } from './i18n/vi';

// Tuổi cây do BE tính từ tháng trồng. Trồng 06/2024, nay 12/2026: năm thứ 3, được 2 năm 6 tháng
export interface TreeAge {
  yearNumber: number;
  years: number;
  months: number;
}

// "2 năm 6 tháng", "2 năm", "6 tháng"
export function treeAgeText({ years, months }: TreeAge): string {
  const text = VI.treeAge;
  const parts = [years && `${years} ${text.years}`, months && `${months} ${text.months}`];
  return parts.filter(Boolean).join(' ') || text.underOneMonth;
}
