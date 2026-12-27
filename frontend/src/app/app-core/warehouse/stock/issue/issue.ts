import { Component, computed, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, pattern, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, parseDecimal } from '~/shared/number-input';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { StockService } from '../stock.service';

// Giá trị của lựa chọn "Dùng chung cả vườn", gửi BE là null
const WHOLE_FARM = 'whole-farm';

// Phiếu xuất dùng
@Component({
  imports: [FieldError, FormField, FormRoot, QuantityPipe, RouterLink],
  selector: 'app-stock-issue',
  templateUrl: './issue.html',
})
export class Issue {
  private readonly router = inject(Router);
  private readonly stockService = inject(StockService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không trừ kho lần nữa
  private readonly requestId = createRequestId();

  protected readonly text = VI.warehouse;
  protected readonly common = VI.common;
  protected readonly wholeFarm = WHOLE_FARM;
  protected readonly today = vnToday();
  protected readonly stock = this.stockService.getStock();
  protected readonly plots = this.stockService.getPlots();
  // Chỉ chọn được vật tư còn hàng
  protected readonly supplies = computed(() =>
    this.stock.hasValue()
      ? this.stock
          .value()
          .supplies.filter((supply) => supply.isActive && Number(supply.quantity) > 0)
      : [],
  );
  protected readonly loadError = computed(() => {
    const error = this.stock.error() ?? this.plots.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly issueForm = form(
    signal({ supplyId: '', place: '', quantity: '', movedOn: this.today, note: '' }),
    (path) => {
      required(path.supplyId, { message: VI.common.required });
      required(path.place, { message: VI.common.required });
      required(path.quantity, { message: VI.common.required });
      pattern(path.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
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
    this.supplies().find((supply) => supply.id === this.issueForm.supplyId().value()),
  );

  private async save(): Promise<void> {
    const { place, quantity, ...value } = this.issueForm().value();
    // Bước 1: Lưu. Máy chủ kiểm tra đủ hàng rồi mới trừ
    await this.stockService.issue({
      ...value,
      requestId: this.requestId,
      quantity: parseDecimal(quantity),
      plotId: place === WHOLE_FARM ? null : place,
    });
    // Bước 2: Về Kho để thấy số mới
    await this.router.navigateByUrl('/warehouse/stock/get-list');
  }
}
