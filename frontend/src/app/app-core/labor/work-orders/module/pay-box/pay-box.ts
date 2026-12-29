import { Component, input, output, signal } from '@angular/core';
import {
  apply,
  form,
  FormField,
  FormRoot,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import {
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { VndPipe } from '~/shared/vnd-pipe';

import { StatusInput, WorkOrder } from '../../work-orders.type';

// Hỏi lại trước khi trả tiền, cho nhập số trừ và lý do. App không tự trừ
@Component({
  imports: [FieldError, FormField, FormRoot, MoneySourceField, VndPipe],
  selector: 'app-work-orders-pay-box',
  styleUrl: './pay-box.scss',
  templateUrl: './pay-box.html',
})
export class PayBox {
  readonly order = input.required<WorkOrder>();
  readonly isBusy = input.required<boolean>();
  readonly paid = output<StatusInput>();
  readonly closed = output<void>();

  protected readonly text = VI.workOrders;
  protected readonly payForm = form(
    signal({ deduction: '', reason: '', source: NO_SOURCE }),
    (path) => {
      pattern(path.deduction, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      validate(path.deduction, ({ value }) =>
        Number(parseMoney(value())) > Number(this.order().leftAmount)
          ? { kind: 'deduction', message: VI.workOrders.deductionTooLarge }
          : undefined,
      );
      required(path.reason, {
        message: VI.common.required,
        when: ({ valueOf }) => hasDeduction(valueOf(path.deduction)),
      });
      apply(path.source, moneySourceSchema);
    },
    { submission: { action: async () => this.paid.emit(this.toInput()) } },
  );

  private toInput(): StatusInput {
    const { deduction, reason, source } = this.payForm().value();
    const paid: StatusInput = { status: 'paid', ...toMoneySource(source) };
    return hasDeduction(deduction)
      ? { ...paid, deduction: parseMoney(deduction), deductionReason: reason }
      : { ...paid, deduction: null };
  }
}

function hasDeduction(text: string): boolean {
  return Number(parseMoney(text)) > 0;
}
