import { DayState, dayState } from '~/shared/day-state';
import { VI } from '~/shared/i18n/vi';

import { Hill, PlotsToday, WorkerToday } from './plots.type';

export interface TodayPerson {
  id: string;
  name: string;
  // Trống là nhân sự làm thường xuyên, không bấm vào làm, về
  state: DayState | undefined;
}

// Một việc đang làm ở đồi hôm nay và những người làm việc đó
export interface TodayJob {
  key: string;
  task: string;
  isLate: boolean;
  people: TodayPerson[];
}

export function hillToday(hill: Hill, today: PlotsToday): TodayJob[] {
  const plotIds = new Set(hill.plots.map(({ id }) => id));
  const jobs = new Map<string, TodayJob>();
  // Việc của tất cả các đồi thì đồi nào đang canh tác cũng có
  const isActive = hill.plots.some((plot) => plot.isActive);
  const addPerson = (plotId: string | null, task: string, isLate: boolean, person: TodayPerson) => {
    if (plotId === null ? !isActive : !plotIds.has(plotId)) return;
    const key = task.toLowerCase();
    const job = jobs.get(key) ?? {
      key,
      task,
      isLate: false,
      people: [],
    };
    job.isLate ||= isLate;
    job.people.push(person);
    jobs.set(key, job);
  };

  for (const item of today.workers) {
    const { id, workerName: name, plotId, taskName, status, isLate } = item;
    addPerson(plotId, taskName, isLate && status === 'in_progress', {
      id,
      name,
      state: workState(item),
    });
  }
  for (const { id, name, plotId, kind, note } of today.staff) {
    addPerson(plotId, note || VI.farmLogs.kinds[kind], false, { id, name, state: undefined });
  }
  return [...jobs.values()];
}

// Đã báo xong thì là xong, dù quên bấm Về
function workState(item: WorkerToday): DayState {
  return item.status === 'in_progress' ? dayState(item) : 'done';
}
