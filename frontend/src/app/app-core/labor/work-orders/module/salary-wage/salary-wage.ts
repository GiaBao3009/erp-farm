import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { MonthSalary, PayInput } from '~/shared/salaries/salaries.type';
import { monthPartText } from '~/shared/salaries/salaries.view';
import { SalaryPayBox } from '~/shared/salaries/salary-pay-box/salary-pay-box';
import { shortDate } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { WageRow } from '../wage-row/wage-row';

const vnd = new VndPipe();
const quantityText = new QuantityPipe();

// Lương một tháng của một người: trả lương, hoặc hủy lần trả bấm nhầm
@Component({
  imports: [RouterLink, SalaryPayBox, WageRow],
  selector: 'app-work-orders-salary-wage',
  styles: ':host { display: grid; gap: 0.75rem; }',
  templateUrl: './salary-wage.html',
})
export class SalaryWage {
  readonly salary = input.required<MonthSalary>();
  readonly canPay = input.required<boolean>();
  readonly canSetRate = input.required<boolean>();
  readonly canCancel = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly paid = output<PayInput>();
  readonly cancelled = output<void>();

  protected readonly text = VI.workOrders;
  protected readonly salaryText = VI.salaries;
  protected readonly common = VI.common;
  // "Lương tháng 12/2026"
  protected readonly work = computed(() => {
    const { month } = this.salary();
    return this.text.salaryOf.replace('{month}', `${month.slice(5, 7)}/${month.slice(0, 4)}`);
  });
  // Lương tháng: mấy ngày của tháng nếu không trọn. Lương ngày: mấy ngày công
  protected readonly term = computed(() => {
    const { payMethod, payRate, workedDays, part } = this.salary();
    if (part) return monthPartText(part);
    if (payMethod === 'monthly') return this.text.noDeduction;
    const days = `${quantityText.transform(workedDays)} ${this.salaryText.days}`;
    return `${days} × ${vnd.transform(payRate ?? '0')}`;
  });
  protected readonly note = computed(() => {
    const { paidOn } = this.salary();
    return paidOn ? `${this.text.paidOn} ${shortDate(paidOn)}` : '';
  });
  protected readonly hasAmount = computed(() => Number(this.salary().amount ?? 0) > 0);

  // Trả xong, hủy xong thì gấp lại
  protected readonly open = linkedSignal<MonthSalary, 'menu' | 'ask' | undefined>({
    source: this.salary,
    computation: () => undefined,
  });
}
