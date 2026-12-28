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
  // Chỉ ghi tên lô khi đồi có nhiều lô
  plotName: string | undefined;
  isLate: boolean;
  people: TodayPerson[];
}

export function hillToday(hill: Hill, today: PlotsToday): TodayJob[] {
  const plotNames = new Map(hill.plots.map(({ id, name }) => [id, name]));
  const jobs = new Map<string, TodayJob>();
  const addPerson = (plotId: string, task: string, isLate: boolean, person: TodayPerson) => {
    if (!plotNames.has(plotId)) return;
    const key = `${plotId}|${task.toLowerCase()}`;
    const job = jobs.get(key) ?? {
      key,
      task,
      plotName: hill.plots.length > 1 ? plotNames.get(plotId) : undefined,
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
