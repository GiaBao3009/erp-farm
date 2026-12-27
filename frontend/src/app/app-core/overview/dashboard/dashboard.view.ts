import { daysBetween } from '~/shared/vn-time';

import { DayWork, HillStatus, HillSummary, HillView, Job, JobDue } from './dashboard.type';

// Gom việc chưa xong của từng người thành từng việc, hạn gần nhất lên đầu
export function groupJobs(items: readonly DayWork[], today: string): Job[] {
  const jobs = new Map<string, Job>();
  for (const item of items) {
    if (item.status !== 'in_progress') continue;
    const key = [item.taskName.toLowerCase(), item.plotId, item.startDate, item.endDate].join('|');
    const job = jobs.get(key) ?? {
      key,
      taskName: item.taskName,
      plotName: item.plotName,
      hillName: item.hillName,
      endDate: item.endDate,
      due: jobDue(item, today),
      days: Math.abs(daysBetween(today, item.endDate)),
      workerNames: [],
    };
    job.workerNames.push(item.workerName);
    jobs.set(key, job);
  }
  return [...jobs.values()].sort(
    (a, b) => a.endDate.localeCompare(b.endDate) || a.taskName.localeCompare(b.taskName, 'vi'),
  );
}

function jobDue(item: DayWork, today: string): JobDue {
  if (item.isLate) return 'late';
  return item.endDate === today ? 'today' : 'upcoming';
}

// Mỗi đồi hiện tình trạng gấp nhất của các việc trên đồi đó
export function hillViews(hills: readonly HillSummary[], jobs: readonly Job[]): HillView[] {
  return hills.map(({ id, name, mapNumber, activePlotCount }) => {
    const own = jobs.filter((job) => job.hillName === name);
    const count = (due: JobDue) => own.filter((job) => job.due === due).length;
    let status: HillStatus = activePlotCount === 0 ? 'forest' : 'idle';
    let jobCount = 0;
    if (count('late') > 0) [status, jobCount] = ['late', count('late')];
    else if (count('today') > 0) [status, jobCount] = ['today', count('today')];
    else if (own.length > 0) [status, jobCount] = ['onTime', own.length];
    return { id, name, mapNumber, status, jobCount };
  });
}
