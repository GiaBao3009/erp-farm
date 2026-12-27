// Tình trạng của một người trong ngày
export type DayState = 'waiting' | 'working' | 'left' | 'done';

export const DAY_STATES: readonly DayState[] = ['waiting', 'working', 'left', 'done'];

interface DayWork {
  status: 'in_progress' | 'done' | 'paid';
  entries: readonly { checkOutAt: string | null }[];
}

export function dayState(item: DayWork): DayState {
  if (item.entries.some((entry) => entry.checkOutAt === null)) return 'working';
  if (item.status !== 'in_progress') return 'done';
  return item.entries.length > 0 ? 'left' : 'waiting';
}
