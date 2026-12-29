import { Component, computed, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { hillText } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { termText } from '~/shared/job-term';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { daysBetween, shortDate, vnDate, vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { StatusInput, WorkOrder } from '../../work-orders.type';
import { PayBox } from '../pay-box/pay-box';
import { WageRow } from '../wage-row/wage-row';

const vnd = new VndPipe();
const quantityText = new QuantityPipe();

// Tiền khoán của một việc: ghi giá, đưa trước hoặc trả tiền
@Component({
  imports: [PayBox, RouterLink, WageRow],
  selector: 'app-work-orders-job-wage',
  styles: ':host { display: grid; gap: 0.75rem; }',
  templateUrl: './job-wage.html',
})
export class JobWage {
  readonly order = input.required<WorkOrder>();
  readonly canUpdate = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly changeStatus = output<StatusInput>();

  protected readonly text = VI.workOrders;
  protected readonly common = VI.common;
  protected readonly work = computed(
    () => `${this.order().taskName}, ${hillText(this.order().hillName)}`,
  );
  protected readonly term = computed(() => termText(this.order().startDate, this.order().endDate));
  protected readonly late = computed(() => {
    const { isLate, doneAt, endDate } = this.order();
    const days = daysBetween(endDate, doneAt ? vnDate(doneAt) : vnToday());
    return isLate ? this.text.lateDays.replace('{days}', String(days)) : undefined;
  });

  // Đã trả hết thì hiện số thực trả, chưa thì hiện số còn phải trả. BE tính
  protected readonly amount = computed(() => {
    const { status, paidAmount, leftAmount } = this.order();
    return status === 'paid' ? paidAmount : leftAmount;
  });
  protected readonly note = computed(() => {
    const { quantity, unit, unitPrice, paidSoFar, deduction, deductionReason, paidAt, status } =
      this.order();
    const isPaid = status === 'paid';
    return [
      ...(quantity
        ? [`${quantityText.transform(quantity)} ${unit} × ${vnd.transform(unitPrice ?? '0')}`]
        : []),
      ...(!isPaid && Number(paidSoFar) > 0
        ? [`${this.text.given} ${vnd.transform(paidSoFar)}`]
        : []),
      ...(deductionReason
        ? [`${this.text.deducted} ${vnd.transform(deduction)}: ${deductionReason}`]
        : []),
      ...(isPaid && paidAt ? [`${this.text.paidOn} ${shortDate(vnDate(paidAt))}`] : []),
    ].join('. ');
  });

  // Đã thanh toán thì khóa, không sửa được nữa
  protected readonly isEditable = computed(
    () => this.canUpdate() && this.order().status !== 'paid',
  );
  protected readonly processUrl = computed(() => ['/labor/work-orders/process', this.order().id]);
  // Mỗi lúc chỉ mở một khối
  protected readonly open = signal<'menu' | 'pay' | undefined>(undefined);

  protected toggleMenu(): void {
    this.open.set(this.open() === 'menu' ? undefined : 'menu');
  }

  protected change(input: StatusInput): void {
    this.open.set(undefined);
    this.changeStatus.emit(input);
  }
}
