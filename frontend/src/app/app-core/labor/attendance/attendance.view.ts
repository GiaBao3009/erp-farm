import { DayState, dayState } from '~/shared/day-state';
import { VI } from '~/shared/i18n/vi';
import { termDays, termText } from '~/shared/job-term';
import { daysBetween, shortDate } from '~/shared/vn-time';

import { DayItem } from './attendance.type';

// Quá hạn đứng riêng một nhóm vì phải lo trước
export type JobGroup = 'late' | DayState;

export const JOB_GROUPS: readonly JobGroup[] = ['late', 'waiting', 'working', 'done'];

export interface JobView {
  item: DayItem;
  group: JobGroup;
  tag: string;
  badge: string;
  // Dòng dưới thanh hạn: từ ngày, đến ngày, đang ở đâu
  term: string;
  // Thanh hạn đầy bao nhiêu phần trăm, chỉ để nhìn
  percent: number;
}

// Việc quá hạn lên đầu, rồi chưa vào làm, đang làm, xong hôm nay
export function jobViews(items: readonly DayItem[], today: string): JobView[] {
  const views = items.map((item) => jobView(item, today));
  return JOB_GROUPS.flatMap((group) => views.filter((view) => view.group === group));
}

// "1 quá hạn, 2 chưa vào làm"
export function countText(views: readonly JobView[]): string {
  return JOB_GROUPS.map((group) => ({
    group,
    count: views.filter((view) => view.group === group).length,
  }))
    .filter(({ count }) => count > 0)
    .map(({ group, count }) => `${count} ${VI.attendance.groups[group]}`)
    .join(', ');
}

export function jobView(item: DayItem, today: string): JobView {
  const text = VI.attendance;
  const { startDate, endDate } = item;
  const state = dayState(item);
  const range = termText(startDate, endDate);
  const lateDays = Math.max(0, daysBetween(endDate, today));

  // Danh sách chỉ có việc xong hôm nay, nên trễ tính tới hôm nay
  if (state === 'done') {
    const end = lateDays > 0 ? text.doneLate.replace('{days}', String(lateDays)) : text.doneOnTime;
    const term = `${range}. ${end}`;
    return {
      item,
      group: 'done',
      tag: text.state.done,
      badge: 'badge--success',
      term,
      percent: 100,
    };
  }
  if (lateDays > 0) {
    const tag = text.lateDays.replace('{days}', String(lateDays));
    const term = `${range}. ${state === 'waiting' ? text.state.waiting : text.notDone}`;
    return { item, group: 'late', tag, badge: 'badge--danger', term, percent: 100 };
  }
  if (state === 'waiting') {
    const waited = daysBetween(startDate, today);
    const promised = text.startLate
      .replace('{date}', shortDate(startDate))
      .replace('{days}', String(waited));
    return {
      item,
      group: 'waiting',
      tag: text.state.waiting,
      badge: waited > 0 ? 'badge--working' : 'badge--neutral',
      term: waited > 0 ? `${range}. ${promised}` : range,
      percent: 0,
    };
  }
  const day = daysBetween(startDate, today) + 1;
  const total = termDays(startDate, endDate);
  const progress = text.dayOf.replace('{day}', String(day)).replace('{total}', String(total));
  return {
    item,
    group: 'working',
    tag: text.state.working,
    badge: 'badge--info',
    term: day > 0 ? `${range}. ${progress}` : range,
    percent: Math.max(0, day / total) * 100,
  };
}
