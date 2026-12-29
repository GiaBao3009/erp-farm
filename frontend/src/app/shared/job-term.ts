import { VI } from './i18n/vi';
import { daysBetween, shortDate } from './vn-time';

// Số ngày khoán, tính cả ngày đầu và ngày cuối
export function termDays(startDate: string, endDate: string): number {
  return daysBetween(startDate, endDate) + 1;
}

// "26/12 đến 28/12 (3 ngày)"
export function termText(startDate: string, endDate: string): string {
  const { until, days } = VI.jobTerm;
  const count = `(${termDays(startDate, endDate)} ${days})`;
  return startDate === endDate
    ? `${shortDate(endDate)} ${count}`
    : `${shortDate(startDate)} ${until} ${shortDate(endDate)} ${count}`;
}
