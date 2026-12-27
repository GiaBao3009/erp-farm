import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';

import { dayState } from '../../attendance.store';
import { DayItem } from '../../attendance.type';

const text = VI.attendance;

// Hàng thẻ số ở đầu danh sách ngày: đếm số người, mỗi chấm là một người
@Component({
  selector: 'app-attendance-day-stats',
  styleUrl: './day-stats.scss',
  templateUrl: './day-stats.html',
})
export class DayStats {
  readonly items = input.required<DayItem[]>();

  protected readonly stats = computed(() => {
    const people = this.items().map((item) => ({ state: dayState(item), isLate: item.isLate }));
    return [
      { label: text.total, color: 'total', dots: people.map(() => true) },
      {
        label: text.state.working,
        color: 'working',
        dots: people.map(({ state }) => state === 'working'),
      },
      { label: text.state.left, color: 'left', dots: people.map(({ state }) => state === 'left') },
      { label: text.late, color: 'late', dots: people.map(({ isLate }) => isLate) },
    ].map((stat) => ({
      ...stat,
      count: stat.dots.filter(Boolean).length,
      // Chấm được tô đứng trước cho dễ nhìn
      dots: stat.dots.sort((a, b) => Number(b) - Number(a)),
    }));
  });
}
