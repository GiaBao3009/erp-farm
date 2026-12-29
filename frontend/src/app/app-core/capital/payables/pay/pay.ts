import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import {
  apply,
  form,
  FormField,
  FormRoot,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import {
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { MONEY_PATTERN, moneyInputText, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { PayablesService } from '../payables.service';

const LIST_URL = '/capital/payables/get-list';

// Trả một lần cho một khoản còn nợ, trả một phần cũng được
@Component({
  imports: [FieldError, FormField, FormRoot, MoneySourceField, RouterLink, VndPipe],
  selector: 'app-payables-pay',
  templateUrl: './pay.html',
})
export class Pay {
  private readonly router = inject(Router);
  private readonly payablesService = inject(PayablesService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  // Lấy từ URL
  readonly id = input.required<string>();

  protected readonly text = VI.payables;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  private readonly payables = this.payablesService.getPayables();
  protected readonly payable = computed(() =>
    this.payables.hasValue()
      ? this.payables.value().items.find(({ id }) => id === this.id())
      : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.payables.error();
    if (error) return apiErrorMessage(error);
    return this.payables.hasValue() && !this.payable() ? this.common.notFound : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  // Điền sẵn số còn nợ, trả một phần thì sửa lại
  protected readonly payForm = form(
    linkedSignal(() => ({
      amount: moneyInputText(this.payable()?.left ?? null),
      paidOn: this.today,
      note: '',
      source: NO_SOURCE,
    })),
    (path) => {
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      validate(path.amount, ({ value }) =>
        Number(parseMoney(value())) > Number(this.payable()?.left)
          ? { kind: 'tooMuch', message: VI.payables.tooMuch }
          : undefined,
      );
      required(path.paidOn, { message: VI.common.required });
      validate(path.paidOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.capital.dateInvalid } : undefined,
      );
      apply(path.source, moneySourceSchema);
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { source, ...value } = this.payForm().value();
    // Bước 1: Lưu
    await this.payablesService.pay(this.id(), {
      ...value,
      ...toMoneySource(source),
      requestId: this.requestId,
      amount: parseMoney(value.amount),
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}
