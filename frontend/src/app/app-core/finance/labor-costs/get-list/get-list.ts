import { Component, computed, inject, signal } from '@angular/core';

import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { VndPipe } from '~/shared/vnd-pipe';
import { vnToday } from '~/shared/vn-time';

import { LaborCostsService } from '../labor-costs.service';

// Báo cáo nhân công: mỗi thợ một dòng theo tháng
@Component({
  imports: [EmptyState, PeriodPicker, VndPipe],
  selector: 'app-labor-costs-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly laborCostsService = inject(LaborCostsService);

  protected readonly text = VI.laborCosts;
  protected readonly common = VI.common;
  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  protected readonly reports = this.laborCostsService.getReports(() =>
    periodOf(this.unit(), this.date()),
  );
  protected readonly errorMessage = computed(() => {
    const error = this.reports.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
