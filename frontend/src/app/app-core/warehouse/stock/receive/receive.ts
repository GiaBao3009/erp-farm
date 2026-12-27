import { Component, computed, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, MONEY_PATTERN, parseDecimal, parseMoney } from '~/shared/number-input';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { StockService } from '../stock.service';

// Phiếu nhập kho
@Component({
  imports: [FieldError, FormField, FormRoot, QuantityPipe, RouterLink],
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

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly receiptForm = form(
    signal({ supplyId: '', quantity: '', unitPrice: '', movedOn: this.today, note: '' }),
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
    },
    submission(this.serverError, () => this.save()),
  );
  protected readonly selected = computed(() =>
    this.supplies().find((supply) => supply.id === this.receiptForm.supplyId().value()),
  );

  private async save(): Promise<void> {
    const value = this.receiptForm().value();
    // Bước 1: Lưu. Giá để trống nghĩa là chưa biết
    await this.stockService.receive({
      ...value,
      requestId: this.requestId,
      quantity: parseDecimal(value.quantity),
      unitPrice: value.unitPrice.trim() ? parseMoney(value.unitPrice) : null,
    });
    // Bước 2: Về Kho để thấy số mới
    await this.router.navigateByUrl('/warehouse/stock/get-list');
  }
}
