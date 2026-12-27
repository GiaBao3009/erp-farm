import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

import { PayrollSummary } from '../../dashboard.type';

// Số việc khoán cần giám đốc xử lý. Chỉ đếm việc, không hiện số tiền
@Component({
  imports: [Icon, RouterLink],
  selector: 'app-dashboard-payroll-links',
  styleUrl: './payroll-links.scss',
  templateUrl: './payroll-links.html',
})
export class PayrollLinks {
  readonly payroll = input.required<PayrollSummary>();

  protected readonly text = VI.overview.payroll;
  protected readonly links = computed(() => [
    { count: this.payroll().unpricedCount, label: this.text.unpriced },
    { count: this.payroll().unpaidCount, label: this.text.unpaid },
  ]);
}
