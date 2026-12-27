import { DatePipe } from '@angular/common';
import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VndPipe } from '~/shared/vnd-pipe';

import { StockService } from '../stock.service';

// Sổ kho: mọi lần nhập, xuất, mới nhất đứng trước
@Component({
  imports: [DatePipe, EmptyState, Icon, QuantityPipe, RouterLink, VndPipe],
  selector: 'app-stock-history',
  styleUrl: './history.scss',
  templateUrl: './history.html',
})
export class History {
  private readonly auth = inject(AuthService);
  private readonly stockService = inject(StockService);

  protected readonly text = VI.warehouse;
  protected readonly common = VI.common;
  protected readonly page = signal(1);
  protected readonly movements = this.stockService.getMovements(this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.movements.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly canReverse = computed(() => this.auth.can('warehouse.stock', 'delete'));

  // Phiếu đang hỏi lại trước khi hủy
  protected readonly confirmingId = signal<string | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async reverse(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Hủy phiếu
      await this.stockService.reverse(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại sổ
      this.confirmingId.set(undefined);
      this.isBusy.set(false);
      this.movements.reload();
    }
  }
}
