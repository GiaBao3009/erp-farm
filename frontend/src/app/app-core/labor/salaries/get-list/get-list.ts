import { Component, computed, inject, signal } from '@angular/core';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { VndPipe } from '~/shared/vnd-pipe';
import { vnToday } from '~/shared/vn-time';

import { SalaryCard } from '../module/salary-card/salary-card';
import { SalariesService } from '~/shared/salaries/salaries.service';
import { PayInput } from '~/shared/salaries/salaries.type';

// Lương nhân sự theo tháng: xem, trả lương, hủy lần trả bấm nhầm
@Component({
  imports: [EmptyState, PeriodPicker, SalaryCard, StatCards],
  selector: 'app-salaries-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly salariesService = inject(SalariesService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.salaries;
  protected readonly common = VI.common;
  protected readonly canPay = computed(() => this.auth.can('labor.salaries', 'create'));
  protected readonly canSetRate = computed(() => this.auth.can('labor.salaries', 'update'));
  protected readonly canCancel = computed(() => this.auth.can('labor.salaries', 'delete'));

  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  protected readonly report = this.salariesService.getReport(this.date);
  protected readonly errorMessage = computed(() => {
    const error = this.report.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.report.hasValue()) return [];
    const { total, paid, unpaid } = this.report.value();
    return [
      {
        label: this.text.total,
        value: this.vnd.transform(total),
        note: this.text.totalNote,
        icon: 'people',
        tone: 'info',
      },
      {
        label: this.text.paid,
        value: this.vnd.transform(paid),
        note: this.text.paidNote,
        icon: 'finance',
        tone: 'success',
      },
      {
        label: this.text.unpaid,
        value: this.vnd.transform(unpaid),
        note: this.text.unpaidNote,
        icon: 'late',
        tone: 'danger',
      },
    ];
  });

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected pay(staffId: string, input: PayInput): Promise<void> {
    return this.run(() => this.salariesService.pay(staffId, input));
  }

  protected cancelPayment(staffId: string): Promise<void> {
    return this.run(() => this.salariesService.cancelPayment(staffId, this.date()));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Gọi API
      await action();
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại số tiền
      this.isBusy.set(false);
      this.report.reload();
    }
  }
}
