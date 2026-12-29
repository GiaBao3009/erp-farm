import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MONEY_PATTERN, moneyInputText, parseMoney } from '~/shared/number-input';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { SalariesService } from '~/shared/salaries/salaries.service';
import { PayMethod } from '~/shared/salaries/salaries.type';

// Đặt lương tháng hoặc lương ngày cho một người
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-salaries-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly salariesService = inject(SalariesService);

  // Mã nhân sự, lấy từ URL
  readonly id = input.required<string>();

  protected readonly text = VI.salaries;
  protected readonly common = VI.common;
  protected readonly methods: readonly PayMethod[] = ['monthly', 'daily'];
  protected readonly report = this.salariesService.getReport(() => vnToday());
  protected readonly salary = computed(() =>
    this.report.hasValue()
      ? this.report.value().items.find((item) => item.staffId === this.id())
      : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.report.error();
    if (error) return apiErrorMessage(error);
    return !this.report.isLoading() && !this.salary() ? VI.common.notFound : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly rateForm = form(
    linkedSignal(() => ({
      payMethod: this.salary()?.payMethod ?? ('monthly' as PayMethod),
      payRate: moneyInputText(this.salary()?.payRate ?? null),
    })),
    (path) => {
      required(path.payRate, { message: VI.common.required });
      pattern(path.payRate, MONEY_PATTERN, { message: VI.common.moneyInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { payMethod, payRate } = this.rateForm().value();
    // Bước 1: Lưu
    await this.salariesService.setRate(this.id(), { payMethod, payRate: parseMoney(payRate) });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl('/labor/salaries/get-list');
  }
}
