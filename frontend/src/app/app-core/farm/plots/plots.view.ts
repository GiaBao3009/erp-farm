import { dayState } from '~/shared/day-state';
import { VI } from '~/shared/i18n/vi';

import { Hill, PlotsToday } from './plots.type';

export type JobState = 'late' | 'waiting' | 'working' | 'done';

export const JOB_BADGES: Record<JobState, string> = {
  late: 'badge--danger',
  waiting: 'badge--neutral',
  working: 'badge--working',
  done: 'badge--success',
};

// Một việc ở đồi hôm nay, tên những người làm việc đó và tình trạng chung
export interface TodayJob {
  key: string;
  task: string;
  names: string[];
  state: JobState;
}

export function hillToday(hill: Hill, today: PlotsToday): TodayJob[] {
  const plotIds = new Set(hill.plots.map(({ id }) => id));
  const jobs = new Map<string, { task: string; names: string[]; states: JobState[] }>();
  // Việc của tất cả các đồi thì đồi nào đang canh tác cũng có
  const isActive = hill.plots.some((plot) => plot.isActive);
  const add = (plotId: string | null, task: string, name: string, state: JobState) => {
    if (plotId === null ? !isActive : !plotIds.has(plotId)) return;
    const key = task.toLowerCase();
    const job = jobs.get(key) ?? { task, names: [], states: [] };
    if (!job.names.includes(name)) job.names.push(name);
    job.states.push(state);
    jobs.set(key, job);
  };

  for (const item of today.workers) {
    const isLate = item.isLate && item.status === 'in_progress';
    add(item.plotId, item.taskName, item.workerName, isLate ? 'late' : dayState(item));
  }
  // Người làm tháng không bấm Vào làm, đã ghi hôm nay thì coi là đang làm
  for (const { name, plotId, kind, note } of today.staff) {
    add(plotId, note || VI.farmLogs.kinds[kind], name, 'working');
  }
  return [...jobs].map(([key, { task, names, states }]) => ({
    key,
    task,
    names,
    state: jobState(states),
  }));
}

// Có người trễ là trễ. Mọi người giống nhau thì theo mọi người, khác nhau là đang làm
function jobState(states: readonly JobState[]): JobState {
  if (states.includes('late')) return 'late';
  return states.every((state) => state === states[0]) ? states[0] : 'working';
}
