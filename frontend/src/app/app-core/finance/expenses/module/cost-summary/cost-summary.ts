import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { VndPipe } from '~/shared/vnd-pipe';

import { ExpenseSummary } from '../../expenses.type';

interface CostPart {
  key: 'labor' | 'salaries' | 'supplies' | 'other';
  label: string;
  amount: string;
  note: string;
}

// Tổng chi phí của kỳ: số tổng thật to, thanh màu chia phần, dưới là từng phần
@Component({
  imports: [Icon, VndPipe],
  selector: 'app-expenses-cost-summary',
  styleUrl: './cost-summary.scss',
  templateUrl: './cost-summary.html',
})
export class CostSummary {
  readonly summary = input.required<ExpenseSummary>();

  protected readonly text = VI.expenses;

  protected readonly parts = computed((): CostPart[] => {
    const { labor, salaries, supplies, otherAmount, otherCount } = this.summary();
    return [
      {
        key: 'labor',
        label: this.text.labor,
        amount: labor.amount,
        note: `${labor.count} ${this.text.laborNote}`,
      },
      // Lương chỉ hiện với người được xem lương
      ...(salaries
        ? [
            {
              key: 'salaries',
              label: this.text.salaries,
              amount: salaries.amount,
              note: `${salaries.count} ${this.text.salariesNote}`,
            } as const,
          ]
        : []),
      {
        key: 'supplies',
        label: this.text.supplies,
        amount: supplies.amount,
        note: `${supplies.count} ${this.text.suppliesNote}`,
      },
      {
        key: 'other',
        label: this.text.other,
        amount: otherAmount,
        note: `${otherCount} ${this.text.otherNote}`,
      },
    ];
  });

  protected readonly change = computed(() => {
    const percent = this.summary().changePercent;
    if (percent === null) return undefined;
    const value = Number(percent);
    if (value === 0) return { text: this.text.unchanged, badge: 'badge--neutral' };
    return value > 0
      ? { text: `${this.text.up} ${value}%`, badge: 'badge--danger' }
      : { text: `${this.text.down} ${-value}%`, badge: 'badge--success' };
  });

  // Thanh màu chỉ để nhìn phần nào lớn hơn: trình duyệt tự chia bề ngang theo số tiền
  protected readonly bars = computed(() => this.parts().filter(({ amount }) => Number(amount) > 0));
}
