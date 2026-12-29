import { Component, computed, inject, signal } from '@angular/core';

import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { SupplyCostsService } from '../supply-costs.service';

// Vật tư theo tháng: đã mua những gì, mỗi đồi đã dùng hết bao nhiêu
@Component({
  imports: [PeriodPicker, QuantityPipe, StatCards, VndPipe],
  selector: 'app-supply-costs-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly supplyCostsService = inject(SupplyCostsService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.supplyCosts;
  protected readonly common = VI.common;
  protected readonly categories = VI.warehouse.categories;
  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  protected readonly report = this.supplyCostsService.getReport(() =>
    periodOf(this.unit(), this.date()),
  );
  protected readonly errorMessage = computed(() => {
    const error = this.report.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.report.hasValue()) return [];
    const { boughtAmount, usedAmount, bought } = this.report.value();
    return [
      {
        label: this.text.boughtAmount,
        value: this.vnd.transform(boughtAmount),
        note: `${bought.length} ${this.text.boughtNote}`,
        icon: 'receive',
        tone: 'danger',
      },
      {
        label: this.text.usedAmount,
        value: this.vnd.transform(usedAmount),
        note: this.text.usedNote,
        icon: 'issue',
        tone: 'info',
      },
    ];
  });
}
