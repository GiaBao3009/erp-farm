import { VI } from '~/shared/i18n/vi';
import { shortDate } from '~/shared/vn-time';

import { Advice, HillAdvice } from './guides.type';

const text = VI.guides.advice;

export interface HillRow extends HillAdvice {
  title: string;
  reason: string;
  // "31/12 đến 02/01. Theo Cẩm nang"
  foot: string;
}

// Chữ hiện cho một đồi, theo tình trạng máy chủ đã xác định
export function hillRow(hill: HillAdvice): HillRow {
  switch (hill.state) {
    case 'todo':
    case 'assigned': {
      const parts = [
        hill.state === 'assigned' ? VI.guides.assigned : daysText(hill),
        hill.source ? text.sources[hill.source] : '',
      ];
      return {
        ...hill,
        title: hill.taskName,
        reason: hill.why,
        foot: parts.filter(Boolean).join('. '),
      };
    }
    case 'nothing':
      return { ...hill, title: text.nothing, reason: hill.why, foot: '' };
    case 'answered':
      return { ...hill, title: '', reason: hill.why, foot: '' };
    case 'no_stage':
      return { ...hill, title: text.noStage, reason: text.noStageNote, foot: '' };
    case 'unusable':
      return { ...hill, title: text.unusable, reason: text.unusableNote, foot: '' };
  }
}

function daysText({ startDate, endDate }: HillAdvice): string {
  if (!startDate) return '';
  if (!endDate || endDate === startDate) return shortDate(startDate);
  return `${shortDate(startDate)} ${text.to} ${shortDate(endDate)}`;
}

// "Dựa trên: nhật ký tới ngày 28/12, dự báo tới ngày 05/01."
export function basisText({ forecastUntil, isLogHidden, logUntil }: Advice): string {
  const noLogs = isLogHidden ? text.hiddenLogs : text.noLogs;
  const logs = logUntil ? `${text.logUntil} ${shortDate(logUntil)}` : noLogs;
  const forecast = forecastUntil
    ? `${text.forecastUntil} ${shortDate(forecastUntil)}`
    : text.noForecast;
  return `${text.basis}: ${logs}, ${forecast}.`;
}
