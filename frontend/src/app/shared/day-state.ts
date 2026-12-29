// Tình trạng một việc khoán. Khoán theo hạn việc nên không có giờ về (Hy chốt 30/12/2026)
export type DayState = 'waiting' | 'working' | 'done';

export const DAY_STATES: readonly DayState[] = ['waiting', 'working', 'done'];

interface DayWork {
  status: 'in_progress' | 'done' | 'paid';
  // Ngày bấm Vào làm lần đầu, null là chưa vào làm
  startedOn: string | null;
}

export function dayState({ status, startedOn }: DayWork): DayState {
  if (status !== 'in_progress') return 'done';
  return startedOn ? 'working' : 'waiting';
}
