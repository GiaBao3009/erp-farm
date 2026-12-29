import { DatePipe } from '@angular/common';
import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, hidden, pattern, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import {
  DECIMAL_PATTERN,
  decimalInputText,
  MONEY_PATTERN,
  moneyInputText,
  parseDecimal,
  parseMoney,
} from '~/shared/number-input';
import { submission } from '~/shared/submission';

import { Payments } from '../module/payments/payments';
import { WorkOrdersService } from '../work-orders.service';
import { PricingInput, PricingMethod, WorkOrder } from '../work-orders.type';

const LIST_URL = '/labor/work-orders/get-list';

interface PricingForm {
  pricingMethod: PricingMethod;
  quantity: string;
  unit: string;
  unitPrice: string;
  amount: string;
  applyToSame: boolean;
}

// Điền tiền khoán cho việc của một người
@Component({
  imports: [DatePipe, FieldError, FormField, FormRoot, HillPipe, Payments, RouterLink],
  selector: 'app-work-orders-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly workOrdersService = inject(WorkOrdersService);

  // Lấy từ URL
  readonly id = input.required<string>();

  protected readonly text = VI.workOrders;
  protected readonly common = VI.common;
  protected readonly pricingMethods: readonly PricingMethod[] = ['lump_sum', 'quantity', 'area'];
  protected readonly order = this.workOrdersService.getOrder(this.id);
  protected readonly saved = computed(() =>
    this.order.hasValue() ? this.order.value() : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.order.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly canEditTask = computed(() => this.auth.can('labor.attendance', 'update'));

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly pricingForm = form(
    linkedSignal<PricingForm>(() => toForm(this.saved())),
    (path) => {
      // Trọn gói chỉ nhập số tiền. Theo số lượng, diện tích thì nhập khối lượng và đơn giá
      hidden(path.amount, { when: ({ valueOf }) => valueOf(path.pricingMethod) !== 'lump_sum' });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      hidden(path.quantity, { when: ({ valueOf }) => valueOf(path.pricingMethod) === 'lump_sum' });
      required(path.quantity, { message: VI.common.required });
      pattern(path.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
      hidden(path.unit, { when: ({ valueOf }) => valueOf(path.pricingMethod) !== 'quantity' });
      required(path.unit, { message: VI.common.required });
      hidden(path.unitPrice, { when: ({ valueOf }) => valueOf(path.pricingMethod) === 'lump_sum' });
      required(path.unitPrice, { message: VI.common.required });
      pattern(path.unitPrice, MONEY_PATTERN, { message: VI.common.moneyInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  protected reload(): void {
    this.order.reload();
  }

  private async save(): Promise<void> {
    // Bước 1: Lưu
    await this.workOrdersService.setPricing(this.id(), toInput(this.pricingForm().value()));
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(LIST_URL);
  }
}

function toForm(order: WorkOrder | undefined): PricingForm {
  const isLumpSum = order?.pricingMethod === 'lump_sum';
  return {
    pricingMethod: order?.pricingMethod ?? 'lump_sum',
    quantity: decimalInputText(order?.quantity ?? null),
    unit: order?.unit ?? '',
    unitPrice: moneyInputText(order?.unitPrice ?? null),
    amount: isLumpSum ? moneyInputText(order.amount) : '',
    applyToSame: false,
  };
}

function toInput(value: PricingForm): PricingInput {
  const isLumpSum = value.pricingMethod === 'lump_sum';
  return {
    pricingMethod: value.pricingMethod,
    quantity: isLumpSum ? null : parseDecimal(value.quantity),
    unit: value.pricingMethod === 'quantity' ? value.unit : null,
    unitPrice: isLumpSum ? null : parseMoney(value.unitPrice),
    amount: isLumpSum ? parseMoney(value.amount) : null,
    applyToSame: value.applyToSame,
  };
}
