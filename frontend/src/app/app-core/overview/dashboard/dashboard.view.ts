import { dueText, dueTone } from '~/shared/due-badge/due-badge';
import { hillText } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { formatQuantity } from '~/shared/quantity-pipe';
import { daysBetween, shortDate } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import {
  Dashboard,
  DayWork,
  HillStatus,
  HillSummary,
  HillView,
  Job,
  JobDue,
  MoneyDue,
  Notice,
} from './dashboard.type';

// Gom việc chưa xong của từng người thành từng việc, hạn gần nhất lên đầu
export function groupJobs(items: readonly DayWork[], today: string): Job[] {
  const jobs = new Map<string, Job>();
  for (const item of items) {
    if (item.status !== 'in_progress') continue;
    const key = [item.taskName.toLowerCase(), item.plotId, item.startDate, item.endDate].join('|');
    const job = jobs.get(key) ?? {
      key,
      taskName: item.taskName,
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

// Việc của đồi này, hoặc của tất cả các đồi. Đồi chưa canh tác thì không tính việc của tất cả các đồi
export function isAtHill(
  item: { hillName: string | null },
  name: string,
  isActive: boolean,
): boolean {
  return item.hillName === null ? isActive : item.hillName === name;
}

// Mỗi đồi hiện tình trạng gấp nhất của các việc trên đồi đó
export function hillViews(hills: readonly HillSummary[], jobs: readonly Job[]): HillView[] {
  return hills.map(({ id, name, mapNumber, activePlotCount }) => {
    const own = jobs.filter((job) => isAtHill(job, name, activePlotCount > 0));
    const count = (due: JobDue) => own.filter((job) => job.due === due).length;
    let status: HillStatus = activePlotCount === 0 ? 'forest' : 'idle';
    let jobCount = 0;
    if (count('late') > 0) [status, jobCount] = ['late', count('late')];
    else if (count('today') > 0) [status, jobCount] = ['today', count('today')];
    else if (own.length > 0) [status, jobCount] = ['onTime', own.length];
    return { id, name, mapNumber, status, jobCount };
  });
}

// Những gì cần chú ý, gấp nhất đứng đầu: việc trễ, tiền quá hạn, sự cố, hạn hôm nay,
// tiền sắp tới hạn, cách ly, vật tư sắp hết, gợi ý tuần này của AI
export function listNotices(data: Dashboard | undefined, jobs: readonly Job[]): Notice[] {
  if (!data) return [];
  const text = VI.overview.topMenu;
  const jobNotice = (job: Job): Notice => ({
    id: `job-${job.key}`,
    icon: 'labor',
    tone: job.due === 'late' ? 'danger' : 'warning',
    title: `${job.taskName}, ${hillText(job.hillName)}`,
    note: job.due === 'late' ? text.late.replace('{days}', String(job.days)) : text.today,
    link: '/labor/attendance/get-list',
  });
  const money = [
    ...(data.loansDue ?? []).map((loan) => moneyNotice('loan', text.loanDue, loan)),
    ...(data.payablesDue ?? []).map((item) => moneyNotice('payable', text.payableDue, item)),
  ];
  return [
    ...jobs.filter((job) => job.due === 'late').map(jobNotice),
    ...money.filter(({ tone }) => tone === 'danger'),
    ...(data.openIncidents ?? []).map((incident): Notice => ({
      id: `incident-${incident.id}`,
      icon: 'alert',
      tone: 'danger',
      title: incident.description,
      note: `${VI.incidents.title} · ${incident.hillName ?? text.wholeFarm}`,
      link: '/incidents/reports/get-list',
    })),
    ...jobs.filter((job) => job.due === 'today').map(jobNotice),
    ...money.filter(({ tone }) => tone !== 'danger'),
    ...(data.quarantines ?? []).map((item): Notice => ({
      id: `quarantine-${item.hillName}`,
      icon: 'spray',
      tone: 'info',
      title: `${item.hillName}: ${text.quarantine}`,
      note: text.quarantineUntil.replace('{date}', shortDate(item.until)),
      link: '/farm/farm-logs/get-list',
    })),
    ...(data.lowSupplies ?? []).map((supply): Notice => ({
      id: `supply-${supply.id}`,
      icon: 'stock',
      tone: 'warning',
      title: supply.name,
      note: text.low.replace('{quantity}', `${formatQuantity(supply.quantity)} ${supply.unit}`),
      link: '/warehouse/stock/get-list',
    })),
    ...adviceNotice(data.weeklyAdviceCount ?? 0),
  ];
}

// AI tự gợi ý sáng thứ Hai. Bấm vào thì mở câu trả lời trong Cẩm nang
function adviceNotice(count: number): Notice[] {
  if (count === 0) return [];
  const text = VI.overview.topMenu;
  return [
    {
      id: 'weekly-advice',
      icon: 'guide',
      tone: 'info',
      title: text.weeklyAdvice,
      note: text.weeklyAdviceNote.replace('{count}', String(count)),
      link: '/farm/guides/get-list',
      queryParams: { advice: 'weekly' },
    },
  ];
}

// Khoản vay đáo hạn, khoản hẹn trả. Bấm vào thì mở thẻ Nợ
function moneyNotice(type: 'loan' | 'payable', title: string, item: MoneyDue): Notice {
  return {
    id: `${type}-${item.id}`,
    icon: 'capital',
    tone: dueTone(item.daysLeft),
    title: `${title}: ${item.party}`,
    note: `${dueText(item.daysLeft)} · ${new VndPipe().transform(item.left)}`,
    link: '/capital/payables/get-list',
  };
}

// "Hôm nay", "Hôm qua", "5 ngày trước"
export function agoText(date: string, today: string): string {
  const text = VI.overview.topMenu.ago;
  const days = daysBetween(date, today);
  if (days <= 0) return text.today;
  return days === 1 ? text.yesterday : text.days.replace('{days}', String(days));
}
