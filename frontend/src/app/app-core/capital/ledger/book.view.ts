import { VI } from '~/shared/i18n/vi';
import { IconName } from '~/shared/icon/icon';
import { moneySourceText } from '~/shared/money-source/money-source';
import { Action, ScreenCode } from '~/shared/screen-code';
import { shortDate, weekdayDate } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { BookLine, FARM_KINDS, FarmKind } from './ledger.type';

// Một dòng đã sẵn chữ để hiện
export interface LineView {
  key: string;
  // Chỉ có ở khoản ghi trong Tài chính, để xóa
  ownId?: string;
  icon: IconName;
  iconTone: string;
  title: string;
  detail: string;
  amount: string;
  amountTone: string;
  // Mở chỗ đã ghi để sửa. Không có quyền thì trống
  link?: { path: string; label: string };
}

export interface DayView {
  date: string;
  title: string;
  // Trống khi trong ngày quỹ không đổi
  total?: { text: string; tone: string };
  lines: LineView[];
}

type Can = (screen: ScreenCode, action: Action) => boolean;

const FARM_SOURCES: Record<
  FarmKind,
  { screen: ScreenCode; action: Action; path: (id: string) => string }
> = {
  labor: {
    screen: 'labor.work-orders',
    action: 'view',
    path: (id) => `/labor/work-orders/process/${id}`,
  },
  salary: { screen: 'labor.salaries', action: 'view', path: () => '/labor/salaries/get-list' },
  supply: { screen: 'warehouse.stock', action: 'view', path: () => '/warehouse/stock/history' },
  expense: {
    screen: 'finance.expenses',
    action: 'update',
    path: (id) => `/finance/expenses/process/${id}`,
  },
};

const LOOKS = {
  income: { icon: 'receive', iconTone: '', amountTone: 'income', sign: '+' },
  spending: { icon: 'issue', iconTone: 'tile--danger', amountTone: 'spending', sign: '-' },
  transfer: { icon: 'repeat', iconTone: 'tile--neutral', amountTone: 'unchanged', sign: '' },
} as const;

const vnd = new VndPipe();

// BE đã xếp ngày mới đứng trước, chỉ việc gom lại
export function groupByDay(items: readonly BookLine[], today: string, can: Can): DayView[] {
  const days: DayView[] = [];
  for (const [index, line] of items.entries()) {
    if (days.at(-1)?.date !== line.movedOn) {
      days.push({
        date: line.movedOn,
        title: dayTitle(line.movedOn, today),
        total: dayTotal(line.dayTotal),
        lines: [],
      });
    }
    days.at(-1)?.lines.push(toLine(line, index, can));
  }
  return days;
}

function dayTitle(date: string, today: string): string {
  return date === today ? `${VI.book.today}, ${shortDate(date)}` : weekdayDate(date);
}

function dayTotal(amount: string): DayView['total'] {
  const value = Number(amount);
  if (value === 0) return undefined;
  return value > 0
    ? { text: `+${vnd.transform(amount)}`, tone: 'income' }
    : { text: vnd.transform(amount), tone: 'spending' };
}

function toLine(line: BookLine, index: number, can: Can): LineView {
  const { icon, iconTone, amountTone, sign } = LOOKS[line.direction];
  // Người góp trả hộ thì quỹ không giảm, nên không tô đỏ
  const isOwnMoney = line.paidFrom !== 'member';
  const source = line.paidFrom === 'bank' ? VI.book.byBank : moneySourceText(line);
  return {
    key: `${line.kind}-${line.id ?? 'sum'}-${index}`,
    icon,
    iconTone: isOwnMoney ? iconTone : 'tile--neutral',
    title: VI.book.kinds[line.kind],
    detail: (line.direction === 'transfer' ? [line.note] : [line.party, line.note, source])
      .filter(Boolean)
      .join(' · '),
    amount: sign + vnd.transform(line.amount),
    amountTone: isOwnMoney ? amountTone : 'unchanged',
    ...actionsOf(line, can),
  };
}

function actionsOf({ id, kind }: BookLine, can: Can): Pick<LineView, 'link' | 'ownId'> {
  if (!id) return {};
  const farmKind = FARM_KINDS.find((item) => item === kind);
  if (farmKind) {
    const { screen, action, path } = FARM_SOURCES[farmKind];
    return can(screen, action) ? { link: { path: path(id), label: VI.book.open[farmKind] } } : {};
  }
  return {
    ownId: id,
    link: can('capital.ledger', 'update')
      ? { path: `/capital/ledger/process/${id}`, label: VI.moneyList.edit }
      : undefined,
  };
}
