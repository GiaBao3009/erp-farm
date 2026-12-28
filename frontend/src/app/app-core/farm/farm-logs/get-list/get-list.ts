import { DatePipe } from '@angular/common';
import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { FarmLogKind } from '~/shared/farm-work';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';

import { FarmLogsService } from '../farm-logs.service';
import { FarmLog } from '../farm-logs.type';

// Mỗi loại việc một biểu tượng, màu nền đặt trong get-list.scss
const KIND_ICONS: Record<FarmLogKind, IconName> = {
  fertilizing: 'farm',
  spraying: 'spray',
  watering: 'water',
  pruning: 'cut',
  mowing: 'cut',
  flower_treatment: 'spray',
  other: 'labor',
};

// Nhật ký canh tác, mới nhất đứng trước
@Component({
  imports: [DatePipe, EmptyState, FormField, Icon, QuantityPipe, RouterLink],
  selector: 'app-farm-logs-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly farmLogsService = inject(FarmLogsService);

  protected readonly text = VI.farmLogs;
  protected readonly common = VI.common;
  protected readonly icons = KIND_ICONS;

  // Xem riêng một đồi. Đổi đồi thì về trang 1
  protected readonly plotId = signal('');
  protected readonly plotField = form(this.plotId);
  protected readonly page = linkedSignal({ source: this.plotId, computation: () => 1 });
  private readonly options = this.farmLogsService.getOptions();
  protected readonly plots = computed(() =>
    this.options.hasValue() ? this.options.value().plots : [],
  );
  protected readonly logs = this.farmLogsService.getLogs(this.plotId, this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.logs.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly canCreate = computed(() => this.auth.can('farm.farm-logs', 'create'));
  protected readonly canCancel = computed(() => this.auth.can('farm.farm-logs', 'delete'));

  // Dòng đang hỏi lại trước khi hủy
  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  // Các nhóm thuốc đã phun trong lần này, mỗi nhóm một lần
  protected groupsOf({ supplies }: FarmLog): string[] {
    return [...new Set(supplies.flatMap(({ moaGroups }) => moaGroups))];
  }

  protected async cancel(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Hủy, máy chủ trả hàng lại kho
      await this.farmLogsService.cancel(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại danh sách
      this.confirmingId.set(undefined);
      this.isBusy.set(false);
      this.logs.reload();
    }
  }
}
