import { DatePipe } from '@angular/common';
import { Component, computed, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VN_TIMEZONE } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { StatusInput, WorkOrder } from '../../work-orders.type';
import { PayBox } from '../pay-box/pay-box';

@Component({
  imports: [DatePipe, HillPipe, InitialPipe, PayBox, QuantityPipe, RouterLink, VndPipe],
  selector: 'app-work-orders-work-order-card',
  styleUrl: './work-order-card.scss',
  templateUrl: './work-order-card.html',
})
export class WorkOrderCard {
  readonly order = input.required<WorkOrder>();
  readonly canUpdate = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly changeStatus = output<StatusInput>();

  protected readonly text = VI.workOrders;
  protected readonly timezone = VN_TIMEZONE;
  // Đã thanh toán thì khóa, không sửa được nữa
  protected readonly isEditable = computed(
    () => this.canUpdate() && this.order().status !== 'paid',
  );
  protected readonly hasPaid = computed(() => Number(this.order().paidSoFar) > 0);
  protected readonly isPaying = signal(false);

  protected pay(input: StatusInput): void {
    this.isPaying.set(false);
    this.changeStatus.emit(input);
  }
}
