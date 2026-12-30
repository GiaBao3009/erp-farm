import { formatDate } from '@angular/common';

// Ngày giờ luôn theo giờ Việt Nam, kể cả khi điện thoại đặt múi giờ khác.
export const VN_TIMEZONE = '+0700';

const LONG_DATE = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'full', timeZone: 'UTC' });
const WEEKDAY = new Intl.DateTimeFormat('vi-VN', { weekday: 'long', timeZone: 'UTC' });

// "2026-12-14"
export function vnDate(time: string | Date): string {
  return formatDate(time, 'yyyy-MM-dd', 'en-US', VN_TIMEZONE);
}

export function vnToday(): string {
  return vnDate(new Date());
}

// Lùi hoặc tới vài ngày: ("2026-12-31", 1) là "2027-01-01"
export function addDays(date: string, days: number): string {
  const time = new Date(`${date}T00:00:00Z`);
  time.setUTCDate(time.getUTCDate() + days);
  return time.toISOString().slice(0, 10);
}

// "Thứ Ba, 15 tháng 12, 2026"
export function longDate(date: string): string {
  return LONG_DATE.format(new Date(`${date}T00:00:00Z`));
}

// "Thứ Ba, 15/12/2026"
export function fullDate(date: string): string {
  return `${weekdayDate(date)}/${date.slice(0, 4)}`;
}

// "Thứ Ba, 15/12", "Chủ Nhật, 20/12"
export function weekdayDate(date: string): string {
  return `${WEEKDAY.format(new Date(`${date}T00:00:00Z`))}, ${shortDate(date)}`;
}

// "T3 15/12", Chủ Nhật là "CN 20/12"
export function shortDay(date: string): string {
  const day = new Date(`${date}T00:00:00Z`).getUTCDay();
  return `${day === 0 ? 'CN' : `T${day + 1}`} ${shortDate(date)}`;
}

// "15/12"
export function shortDate(date: string): string {
  return `${date.slice(8, 10)}/${date.slice(5, 7)}`;
}

// Số ngày từ ngày này tới ngày kia: ("2026-12-31", "2027-01-02") là 2
export function daysBetween(from: string, to: string): number {
  return Math.round((Date.parse(to) - Date.parse(from)) / 86_400_000);
}

// Giờ từ BE sang ô nhập giờ: "06:42"
export function vnTimeText(time: string): string {
  return formatDate(time, 'HH:mm', 'en-US', VN_TIMEZONE);
}

// Ô nhập giờ sang giờ gửi BE
export function vnTimeToIso(date: string, time: string): string {
  return new Date(`${date}T${time}:00+07:00`).toISOString();
}
