import { DatePipe } from '@angular/common';
import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { SalaryPayBox } from '~/shared/salaries/salary-pay-box/salary-pay-box';
import { monthPartText } from '~/shared/salaries/salaries.view';
import { PayInput, Salary } from '~/shared/salaries/salaries.type';
import { VndPipe } from '~/shared/vnd-pipe';

// Lương một người trong tháng. Trả và hủy đều hỏi lại trước khi làm
@Component({
  imports: [DatePipe, InitialPipe, QuantityPipe, RouterLink, SalaryPayBox, VndPipe],
  selector: 'app-salaries-salary-card',
  styleUrl: './salary-card.scss',
  templateUrl: './salary-card.html',
})
export class SalaryCard {
  readonly salary = input.required<Salary>();
  // Một ngày bất kỳ trong tháng đang xem
  readonly month = input.required<string>();
  readonly canPay = input.required<boolean>();
  readonly canSetRate = input.required<boolean>();
  readonly canCancel = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly paid = output<PayInput>();
  readonly cancelled = output<void>();

  protected readonly text = VI.salaries;
  protected readonly hasAmount = computed(() => Number(this.salary().amount ?? 0) > 0);
  protected readonly partText = computed(() => {
    const { part } = this.salary();
    return part && monthPartText(part);
  });

  // Đổi số liệu (trả xong, đổi tháng) thì đóng hộp hỏi lại
  protected readonly isConfirming = linkedSignal({
    source: this.salary,
    computation: () => false,
  });
}
