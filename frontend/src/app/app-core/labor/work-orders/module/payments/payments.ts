import { Component, computed, inject, input, output, signal } from '@angular/core';
import {
  apply,
  form,
  FormField,
  FormRoot,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MoneyItem, MoneyList } from '~/shared/money-list/money-list';
import {
  MoneySourceField,
  moneySourceSchema,
  moneySourceText,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { WorkOrdersService } from '../../work-orders.service';
import { WorkOrderDetail } from '../../work-orders.type';

// Các lần đã trả cho thợ, và ô ghi thêm một lần: ứng trước hoặc trả bớt
@Component({
  imports: [FieldError, FormField, FormRoot, MoneyList, MoneySourceField, VndPipe],
  selector: 'app-work-orders-payments',
  styleUrl: './payments.scss',
  templateUrl: './payments.html',
})
export class Payments {
  private readonly workOrdersService = inject(WorkOrdersService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã. Lưu xong thì đổi mã cho lần trả sau
  private requestId = createRequestId();

  readonly order = input.required<WorkOrderDetail>();
  // Đã ghi hoặc xóa một lần trả, trang ngoài tải lại
  readonly changed = output<void>();

  protected readonly text = VI.workOrders;
  protected readonly today = vnToday();
  protected readonly isLocked = computed(() => this.order().status === 'paid');
  protected readonly canPay = computed(
    () => !this.isLocked() && Number(this.order().leftAmount ?? 0) > 0,
  );
  protected readonly items = computed<MoneyItem[]>(() =>
    this.order().payments.map((payment) => ({
      id: payment.id,
      date: payment.paidOn,
      title: payment.note || this.text.onePayment,
      detail: moneySourceText(payment),
      amount: payment.amount,
    })),
  );

  protected readonly isBusy = signal(false);
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly payForm = form(
    signal(this.emptyForm()),
    (path) => {
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      validate(path.amount, ({ value }) =>
        Number(parseMoney(value())) > Number(this.order().leftAmount)
          ? { kind: 'tooMuch', message: VI.workOrders.tooMuch }
          : undefined,
      );
      required(path.paidOn, { message: VI.common.required });
      validate(path.paidOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.capital.dateInvalid } : undefined,
      );
      apply(path.source, moneySourceSchema);
    },
    submission(this.serverError, () => this.pay()),
  );

  private emptyForm() {
    return { amount: '', paidOn: this.today, note: '', source: NO_SOURCE };
  }

  private async pay(): Promise<void> {
    const { source, ...value } = this.payForm().value();
    // Bước 1: Lưu
    await this.workOrdersService.pay(this.order().id, {
      ...value,
      ...toMoneySource(source),
      requestId: this.requestId,
      amount: parseMoney(value.amount),
    });
    // Bước 2: Dọn ô nhập, tải lại
    this.requestId = createRequestId();
    this.payForm().reset(this.emptyForm());
    this.changed.emit();
  }

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.serverError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.workOrdersService.removePayment(this.order().id, id);
    } catch (error) {
      this.serverError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại
      this.isBusy.set(false);
      this.changed.emit();
    }
  }
}
