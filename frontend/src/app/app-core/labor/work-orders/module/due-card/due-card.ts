import { Component, computed, input } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { VndPipe } from '~/shared/vnd-pipe';

import { Wages } from '../../work-orders.type';

const vnd = new VndPipe();

// Còn phải trả bao nhiêu: số tổng thật to, chia tiền khoán và lương. Mọi số do BE cộng
@Component({
  imports: [Icon, VndPipe],
  selector: 'app-work-orders-due-card',
  styleUrl: './due-card.scss',
  templateUrl: './due-card.html',
})
export class DueCard {
  readonly wages = input.required<Wages>();

  protected readonly text = VI.workOrders;
  protected readonly note = computed(() =>
    this.text.dueNote.replace('{amount}', vnd.transform(this.wages().paidThisMonth)),
  );
  protected readonly parts = computed(() => {
    const { jobs, salaryDueAmount, salaries } = this.wages();
    const late = jobs.lateCount > 0 ? `, ${jobs.lateCount} ${this.text.jobsPartLate}` : '';
    return [
      {
        key: 'labor',
        label: this.text.jobsPart,
        amount: jobs.dueAmount,
        note: `${jobs.dueCount} ${this.text.jobsPartNote}${late}`,
      },
      // Lương chỉ hiện với người được xem lương
      ...(salaryDueAmount !== null && salaries
        ? [
            {
              key: 'salaries',
              label: this.text.salariesPart,
              amount: salaryDueAmount,
              note: `${salaries.due.length} ${this.text.salariesPartNote}`,
            },
          ]
        : []),
    ];
  });
  // Thanh màu chỉ để nhìn phần nào lớn hơn
  protected readonly bars = computed(() => this.parts().filter(({ amount }) => Number(amount) > 0));
}
