// Khoảng thời gian để xem số liệu: một ngày, một tháng hoặc một năm
export type PeriodUnit = 'day' | 'month' | 'year';

export interface Period {
  from: string;
  to: string;
}

// Ngày đầu và ngày cuối của kỳ có chứa `date` ("2026-12-28")
export function periodOf(unit: PeriodUnit, date: string): Period {
  if (unit === 'day') return { from: date, to: date };
  const [year, month] = date.split('-').map(Number);
  if (unit === 'year') return { from: `${year}-01-01`, to: `${year}-12-31` };
  // Ngày 0 của tháng sau là ngày cuối tháng này
  const last = new Date(Date.UTC(year, month, 0)).toISOString().slice(0, 10);
  return { from: `${last.slice(0, 7)}-01`, to: last };
}

// Lùi hoặc tới một kỳ, trả về ngày đầu của kỳ đó
export function movePeriod(unit: PeriodUnit, date: string, step: 1 | -1): string {
  const { from } = periodOf(unit, date);
  const [year, month, day] = from.split('-').map(Number);
  const moved =
    unit === 'day'
      ? Date.UTC(year, month - 1, day + step)
      : unit === 'month'
        ? Date.UTC(year, month - 1 + step, 1)
        : Date.UTC(year + step, 0, 1);
  return new Date(moved).toISOString().slice(0, 10);
}

// "28/12/2026", "Tháng 12/2026", "Năm 2026"
export function periodLabel(unit: PeriodUnit, date: string): string {
  const [year, month, day] = date.split('-');
  if (unit === 'day') return `${day}/${month}/${year}`;
  return unit === 'month' ? `Tháng ${month}/${year}` : `Năm ${year}`;
}
