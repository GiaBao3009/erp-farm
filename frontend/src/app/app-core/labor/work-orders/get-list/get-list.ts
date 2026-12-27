import { Component, computed, inject, signal } from '@angular/core';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';

import { WorkOrderCard } from '../module/work-order-card/work-order-card';
import { WorkOrdersService } from '../work-orders.service';
import { StatusInput, WorkOrderFilter } from '../work-orders.type';

@Component({
  imports: [EmptyState, WorkOrderCard],
  selector: 'app-work-orders-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly workOrdersService = inject(WorkOrdersService);

  protected readonly text = VI.workOrders;
  protected readonly common = VI.common;
  protected readonly filters: readonly { filter: WorkOrderFilter; label: string }[] = [
    { filter: {}, label: VI.workOrders.all },
    { filter: { unpriced: true }, label: VI.workOrders.unpriced },
    { filter: { status: 'in_progress' }, label: VI.workOrders.status.in_progress },
    { filter: { status: 'done' }, label: VI.workOrders.status.done },
    { filter: { status: 'paid' }, label: VI.workOrders.status.paid },
  ];

  protected readonly query = signal({ page: 1, filter: this.filters[0].filter });
  protected readonly orders = this.workOrdersService.getOrders(this.query);
  protected readonly canUpdate = computed(() => this.auth.can('labor.work-orders', 'update'));
  protected readonly errorMessage = computed(() => {
    const error = this.orders.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected filterBy(filter: WorkOrderFilter): void {
    this.query.set({ page: 1, filter });
  }

  protected goToPage(page: number): void {
    this.query.update((query) => ({ ...query, page }));
  }

  protected async changeStatus(id: string, input: StatusInput): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu trạng thái
      await this.workOrdersService.changeStatus(id, input);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại dù thành công hay lỗi, vì người khác có thể vừa đổi việc này
      this.isBusy.set(false);
      this.orders.reload();
    }
  }
}
