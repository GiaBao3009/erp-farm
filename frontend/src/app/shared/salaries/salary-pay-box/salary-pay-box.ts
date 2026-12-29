import { Component, computed, input, output, signal } from '@angular/core';
import { form } from '@angular/forms/signals';

import { VI } from '~/shared/i18n/vi';
import {
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { periodOf } from '~/shared/period';
import { vnToday } from '~/shared/vn-time';

import { PayInput } from '../salaries.type';

// Hỏi ngày trả, tiền từ đâu rồi mới trả lương. Dùng ở thẻ Tiền công và trang Lương từng tháng
@Component({
  imports: [MoneySourceField],
  selector: 'app-salary-pay-box',
  styleUrl: './salary-pay-box.scss',
  templateUrl: './salary-pay-box.html',
})
export class SalaryPayBox {
  // Một ngày bất kỳ trong tháng được trả
  readonly month = input.required<string>();
  // Số tiền đang hiện, BE so lại trước khi ghi
  readonly amount = input.required<string>();
  readonly isBusy = input.required<boolean>();
  readonly paid = output<PayInput>();
  readonly closed = output<void>();

  protected readonly text = VI.salaries;
  protected readonly today = vnToday();
  // Ngày trả sớm nhất là đầu tháng được trả
  protected readonly firstDay = computed(() => periodOf('month', this.month()).from);
  // Tháng chưa hết mà trả thì các ngày còn lại không chấm công được nữa
  protected readonly isMonthOpen = computed(() => periodOf('month', this.month()).to > this.today);
  protected readonly paidOn = signal(this.today);
  protected readonly source = form(signal(NO_SOURCE), moneySourceSchema);
  protected readonly isDateValid = computed(
    () => this.paidOn() >= this.firstDay() && this.paidOn() <= this.today,
  );

  protected confirm(): void {
    // Chưa ghi tên người trả hộ thì hiện câu báo lỗi ở ô đó
    this.source.payer().markAsTouched();
    if (!this.isDateValid() || this.source().invalid()) return;
    this.paid.emit({
      month: this.firstDay(),
      paidOn: this.paidOn(),
      amount: this.amount(),
      ...toMoneySource(this.source().value()),
    });
  }
}
