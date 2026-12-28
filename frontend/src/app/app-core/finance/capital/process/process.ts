import { Component, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { CapitalService } from '../capital.service';
import { CAPITAL_KINDS, CapitalKind } from '../capital.type';

// Ghi một khoản thu chi vốn
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-capital-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly capitalService = inject(CapitalService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  protected readonly text = VI.capital;
  protected readonly common = VI.common;
  protected readonly kinds = CAPITAL_KINDS;
  protected readonly today = vnToday();
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly capitalForm = form(
    signal({
      kind: '' as CapitalKind | '',
      party: '',
      amount: '',
      enteredOn: this.today,
      note: '',
    }),
    (path) => {
      required(path.kind, { message: VI.common.required });
      required(path.party, { message: VI.common.required });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.enteredOn, { message: VI.common.required });
      validate(path.enteredOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.capital.dateInvalid } : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { kind, ...value } = this.capitalForm().value();
    if (!kind) return;
    // Bước 1: Lưu
    await this.capitalService.create({
      ...value,
      kind,
      requestId: this.requestId,
      amount: parseMoney(value.amount),
    });
    // Bước 2: Về Tài chính để thấy tổng mới
    await this.router.navigateByUrl('/finance/capital/get-list');
  }
}
