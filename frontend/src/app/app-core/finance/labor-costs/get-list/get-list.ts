import { Component, computed, inject, signal } from '@angular/core';

import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { VndPipe } from '~/shared/vnd-pipe';
import { vnToday } from '~/shared/vn-time';

import { LaborCostsService } from '../labor-costs.service';
import { PaymentFilter } from '../labor-costs.type';

// Báo cáo nhân công theo tháng: tổng đã trả, còn nợ và mỗi thợ một dòng
@Component({
  imports: [EmptyState, PeriodPicker, StatCards, VndPipe],
  selector: 'app-labor-costs-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly laborCostsService = inject(LaborCostsService);

  private readonly vnd = new VndPipe();

  protected readonly text = VI.laborCosts;
  protected readonly common = VI.common;
  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  protected readonly report = this.laborCostsService.getReport(() =>
    periodOf(this.unit(), this.date()),
  );
  protected readonly errorMessage = computed(() => {
    const error = this.report.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.report.hasValue()) return [];
    const { doneCount, doneAmount, paidAmount, unpaidAmount } = this.report.value();
    return [
      {
        label: this.text.doneAmount,
        value: this.vnd.transform(doneAmount),
        note: `${doneCount} ${this.text.doneNote}`,
        icon: 'list',
        tone: 'info',
      },
      {
        label: this.text.paid,
        value: this.vnd.transform(paidAmount),
        note: this.text.paidNote,
        icon: 'finance',
        tone: 'success',
      },
      {
        label: this.text.unpaidAmount,
        value: this.vnd.transform(unpaidAmount),
        note: this.text.unpaidNote,
        icon: 'people',
        tone: 'danger',
      },
    ];
  });

  // Lọc thợ còn nợ, thợ đã trả hết. BE đã đánh dấu sẵn từng thợ
  protected readonly filter = signal<PaymentFilter>('all');
  private readonly groups = computed(() => {
    const all = this.report.hasValue() ? this.report.value().workers : [];
    return {
      all,
      unpaid: all.filter((worker) => worker.isUnpaid),
      paid: all.filter((worker) => !worker.isUnpaid),
    };
  });
  protected readonly filters = computed(() =>
    (['all', 'unpaid', 'paid'] as const).map((value) => ({
      value,
      label: this.text.filters[value],
      count: this.groups()[value].length,
    })),
  );
  protected readonly workers = computed(() => this.groups()[this.filter()]);
}
