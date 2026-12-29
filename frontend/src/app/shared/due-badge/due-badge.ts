import { Component, computed, input } from '@angular/core';

import { VI } from '../i18n/vi';

// Hy chốt 29/12/2026: nhắc trước 30 ngày, còn 7 ngày thì nhắc gấp, quá hạn thì đỏ
const URGENT_DAYS = 7;
export const SOON_DAYS = 30;

// Số âm là đã quá hạn
export function dueText(daysLeft: number): string {
  if (daysLeft < 0) return VI.due.overdue.replace('{days}', String(-daysLeft));
  return daysLeft === 0 ? VI.due.today : VI.due.left.replace('{days}', String(daysLeft));
}

export function dueTone(daysLeft: number): 'danger' | 'warning' | 'info' {
  if (daysLeft < 0) return 'danger';
  return daysLeft <= URGENT_DAYS ? 'warning' : 'info';
}

// Nhãn hạn trả: "Quá hạn 3 ngày", "Đến hạn hôm nay", "Còn 12 ngày"
@Component({
  selector: 'app-due-badge',
  template: `
    <span class="badge" [class]="tone()">
      {{ text() }}
    </span>
  `,
})
export class DueBadge {
  readonly daysLeft = input.required<number>();

  protected readonly text = computed(() => dueText(this.daysLeft()));
  // Còn lâu thì màu xám
  protected readonly tone = computed(() => {
    const days = this.daysLeft();
    return days > SOON_DAYS ? 'badge--neutral' : `badge--${dueTone(days)}`;
  });
}
