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
  MoneySource,
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { MONEY_PATTERN, moneyInputText, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { ExpensesService } from '../expenses.service';

interface ExpenseForm {
  note: string;
  amount: string;
  spentOn: string;
  source: MoneySource;
}

// Ghi một khoản chi khác, hoặc sửa khoản đã ghi
@Component({
  imports: [FieldError, FormField, FormRoot, MoneySourceField, RouterLink],
  selector: 'app-expenses-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly expensesService = inject(ExpensesService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  // Lấy từ URL, trống là ghi khoản mới
  readonly id = input<string>();

  protected readonly text = VI.expenses;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly saved = this.expensesService.getExpense(this.id);
  protected readonly loadError = computed(() => {
    const error = this.saved.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly expenseForm = form(
    linkedSignal<ExpenseForm>(() => {
      if (!this.saved.hasValue()) {
        return { note: '', amount: '', spentOn: this.today, source: NO_SOURCE };
      }
      const { note, amount, spentOn, paidFrom, payer } = this.saved.value();
      return { note, amount: moneyInputText(amount), spentOn, source: { paidFrom, payer } };
    }),
    (path) => {
      required(path.note, { message: VI.common.required });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.spentOn, { message: VI.common.required });
      validate(path.spentOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.expenses.dateInvalid } : undefined,
      );
      apply(path.source, moneySourceSchema);
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { source, ...value } = this.expenseForm().value();
    const id = this.id();
    const expense = {
      ...value,
      ...toMoneySource(source),
      requestId: this.requestId,
      amount: parseMoney(value.amount),
    };
    // Bước 1: Lưu
    if (id) await this.expensesService.update(id, expense);
    else await this.expensesService.create(expense);
    // Bước 2: Về Chi phí để thấy tổng mới
    await this.router.navigateByUrl('/finance/expenses/get-list');
  }
}
