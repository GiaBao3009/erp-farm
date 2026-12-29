import { DatePipe } from '@angular/common';
import { Component, computed, input, linkedSignal, output, signal } from '@angular/core';
import { form } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';
import {
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { periodOf } from '~/shared/period';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VndPipe } from '~/shared/vnd-pipe';
import { vnToday } from '~/shared/vn-time';

import { PayInput, Salary } from '../../salaries.type';

// Lương một người trong tháng. Trả và hủy đều hỏi lại trước khi làm
@Component({
  imports: [DatePipe, InitialPipe, MoneySourceField, QuantityPipe, RouterLink, VndPipe],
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
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  // Ngày trả sớm nhất là đầu tháng được trả
  protected readonly firstDay = computed(() => periodOf('month', this.month()).from);
  // Tháng chưa hết mà trả thì các ngày còn lại không chấm công được nữa
  protected readonly isMonthOpen = computed(() => periodOf('month', this.month()).to > this.today);
  protected readonly hasAmount = computed(() => Number(this.salary().amount ?? 0) > 0);

  // Đổi số liệu (trả xong, đổi tháng) thì đóng hộp hỏi lại
  protected readonly isConfirming = linkedSignal({
    source: this.salary,
    computation: () => false,
  });
  protected readonly paidOn = signal(this.today);
  protected readonly source = form(signal(NO_SOURCE), moneySourceSchema);
  protected readonly isDateValid = computed(
    () => this.paidOn() >= this.firstDay() && this.paidOn() <= this.today,
  );

  protected confirmPay(): void {
    const { amount } = this.salary();
    // Chưa ghi tên người trả hộ thì hiện câu báo lỗi ở ô đó
    this.source.payer().markAsTouched();
    if (amount === null || !this.isDateValid() || this.source().invalid()) return;
    const source = toMoneySource(this.source().value());
    this.paid.emit({ month: this.firstDay(), paidOn: this.paidOn(), amount, ...source });
  }
}
