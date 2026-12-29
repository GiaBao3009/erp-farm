import { Component, computed, inject, signal } from '@angular/core';
import {
  apply,
  form,
  FormField,
  FormRoot,
  hidden,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import {
  ANY_MONEY,
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  PaidFrom,
  toMoneySource,
} from '~/shared/money-source/money-source';
import { DECIMAL_PATTERN, MONEY_PATTERN, parseDecimal, parseMoney } from '~/shared/number-input';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { StockService } from '../stock.service';

// Phiếu nhập kho
@Component({
  imports: [FieldError, FormField, FormRoot, MoneySourceField, QuantityPipe, RouterLink],
  selector: 'app-stock-receive',
  templateUrl: './receive.html',
})
export class Receive {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly stockService = inject(StockService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm phiếu
  private readonly requestId = createRequestId();

  protected readonly text = VI.warehouse;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly stock = this.stockService.getStock();
  protected readonly supplies = computed(() =>
    this.stock.hasValue() ? this.stock.value().supplies.filter((supply) => supply.isActive) : [],
  );
  protected readonly loadError = computed(() => {
    const error = this.stock.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly canSeePrices = computed(() => this.auth.can('warehouse.prices', 'view'));

  protected readonly sources: readonly PaidFrom[] = [...ANY_MONEY, 'credit'];

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly receiptForm = form(
    signal({
      supplyId: '',
      quantity: '',
      unitPrice: '',
      movedOn: this.today,
      note: '',
      source: NO_SOURCE,
      seller: '',
      dueOn: '',
    }),
    (path) => {
      required(path.supplyId, { message: VI.common.required });
      required(path.quantity, { message: VI.common.required });
      pattern(path.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
      pattern(path.unitPrice, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.movedOn, { message: VI.common.required });
      validate(path.movedOn, ({ value }) =>
        value() > this.today
          ? { kind: 'future', message: VI.warehouse.movement.dateInvalid }
          : undefined,
      );
      // Có giá mua thì mới hỏi trả bằng gì. Mua chịu thì cần tên người bán
      hidden(path.source, { when: ({ valueOf }) => !valueOf(path.unitPrice).trim() });
      apply(path.source, moneySourceSchema);
      hidden(path.seller, {
        when: ({ valueOf }) =>
          !valueOf(path.unitPrice).trim() || valueOf(path.source.paidFrom) !== 'credit',
      });
      required(path.seller, { message: VI.common.required });
      validate(path.dueOn, ({ value, valueOf }) =>
        value() && value() < valueOf(path.movedOn)
          ? { kind: 'early', message: VI.payables.dueInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );
  protected readonly selected = computed(() =>
    this.supplies().find((supply) => supply.id === this.receiptForm.supplyId().value()),
  );

  private async save(): Promise<void> {
    const { source, seller, dueOn, ...value } = this.receiptForm().value();
    const hasPrice = value.unitPrice.trim() !== '';
    const isCredit = hasPrice && source.paidFrom === 'credit';
    // Bước 1: Lưu. Giá để trống nghĩa là chưa biết
    await this.stockService.receive({
      ...value,
      requestId: this.requestId,
      quantity: parseDecimal(value.quantity),
      unitPrice: hasPrice ? parseMoney(value.unitPrice) : null,
      ...(hasPrice ? toMoneySource(source) : NO_SOURCE),
      credit: isCredit ? { seller, dueOn: dueOn || null } : null,
    });
    // Bước 2: Về Kho để thấy số mới
    await this.router.navigateByUrl('/warehouse/stock/get-list');
  }
}
