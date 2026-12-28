import { Component, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { ExpensesService } from '../expenses.service';

// Ghi một khoản chi khác
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-expenses-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly expensesService = inject(ExpensesService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  protected readonly text = VI.expenses;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly expenseForm = form(
    signal({ note: '', amount: '', spentOn: this.today }),
    (path) => {
      required(path.note, { message: VI.common.required });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.spentOn, { message: VI.common.required });
      validate(path.spentOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.expenses.dateInvalid } : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const value = this.expenseForm().value();
    // Bước 1: Lưu
    await this.expensesService.create({
      ...value,
      requestId: this.requestId,
      amount: parseMoney(value.amount),
    });
    // Bước 2: Về Chi phí để thấy tổng mới
    await this.router.navigateByUrl('/finance/expenses/get-list');
  }
}
