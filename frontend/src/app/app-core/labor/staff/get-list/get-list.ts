import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { vnToday } from '~/shared/vn-time';

import { StaffCard } from '../module/staff-card/staff-card';
import { StaffService } from '../staff.service';
import { DayInput, WorkInput } from '../staff.type';

// Chấm công nhân sự làm thường xuyên: mỗi người một lịch tháng
@Component({
  imports: [EmptyState, Icon, PeriodPicker, RouterLink, StaffCard],
  selector: 'app-staff-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly staffService = inject(StaffService);

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('labor.staff', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('labor.staff', 'update'));

  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  protected readonly staff = this.staffService.getMonth(this.date);
  // Đồi để chọn khi ghi trong ngày ở đâu
  protected readonly plots = this.staffService.getPlots();
  protected readonly plotOptions = computed(() =>
    this.plots.hasValue() ? this.plots.value() : [],
  );
  protected readonly errorMessage = computed(() => {
    const error = this.staff.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected markDay(id: string, input: DayInput): Promise<void> {
    return this.run(() => this.staffService.markDay(id, input));
  }

  protected addWork(id: string, input: WorkInput): Promise<void> {
    return this.run(() => this.staffService.addWork(id, input));
  }

  protected removeWork(id: string, workId: string): Promise<void> {
    return this.run(() => this.staffService.removeWork(id, workId));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu
      await action();
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại lịch và số ngày công
      this.isBusy.set(false);
      this.staff.reload();
    }
  }
}
