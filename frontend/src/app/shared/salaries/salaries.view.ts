import { VI } from '~/shared/i18n/vi';
import { shortDate } from '~/shared/vn-time';

import { MonthPart } from './salaries.type';

// "16/31 ngày, vào làm 16/12", "20/31 ngày, nghỉ hẳn 20/12"
export function monthPartText({ days, monthDays, startedOn, endedOn }: MonthPart): string {
  const text = VI.salaries;
  return [
    `${days}/${monthDays} ${text.partDays}`,
    ...(startedOn ? [`${text.partStarted} ${shortDate(startedOn)}`] : []),
    ...(endedOn ? [`${text.partEnded} ${shortDate(endedOn)}`] : []),
  ].join(', ');
}
