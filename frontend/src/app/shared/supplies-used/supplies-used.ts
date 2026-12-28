import { Component, computed, input } from '@angular/core';
import {
  applyEach,
  FieldTree,
  FormField,
  max,
  min,
  pattern,
  required,
  schema,
  validate,
} from '@angular/forms/signals';

import { SuppliesUsed, SupplyOption } from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, parseDecimal } from '~/shared/number-input';
import { QuantityPipe } from '~/shared/quantity-pipe';

export interface SuppliesForm {
  supplies: { supplyId: string; quantity: string }[];
  quarantineDays: number | null;
}

export const suppliesSchema = schema<SuppliesForm>((path) => {
  applyEach(path.supplies, (item) => {
    required(item.supplyId, { message: VI.common.required });
    validate(item.supplyId, ({ value, valueOf }) => {
      const same = valueOf(path.supplies).filter(({ supplyId }) => supplyId === value());
      return value() && same.length > 1
        ? { kind: 'duplicate', message: VI.farmLogs.duplicateSupply }
        : undefined;
    });
    required(item.quantity, { message: VI.common.required });
    pattern(item.quantity, DECIMAL_PATTERN, { message: VI.common.quantityInvalid });
  });
  min(path.quarantineDays, 1, { message: VI.farmLogs.quarantineInvalid });
  max(path.quarantineDays, 365, { message: VI.farmLogs.quarantineInvalid });
});

export function toSuppliesUsed(value: SuppliesForm, hasQuarantine: boolean): SuppliesUsed {
  return {
    quarantineDays: hasQuarantine ? value.quarantineDays : null,
    supplies: value.supplies.map((item) => ({ ...item, quantity: parseDecimal(item.quantity) })),
  };
}

// Các ô nhập vật tư đã dùng và số ngày cách ly. Dùng ở form nhật ký và khi bấm Xong việc
@Component({
  imports: [FieldError, FormField, QuantityPipe],
  selector: 'app-supplies-used',
  styleUrl: './supplies-used.scss',
  templateUrl: './supplies-used.html',
})
export class SuppliesUsedField {
  readonly field = input.required<FieldTree<SuppliesForm>>();
  readonly supplies = input.required<readonly SupplyOption[]>();
  readonly hasQuarantine = input.required<boolean>();
  readonly hint = input<string>(VI.farmLogs.suppliesHint);

  protected readonly text = VI.farmLogs;
  // Vật tư còn hàng trong kho. Nông cụ, máy dùng xong vẫn còn nên không trừ ở đây
  protected readonly inStock = computed(() =>
    this.supplies().filter(({ category, quantity }) => category !== 'tool' && Number(quantity) > 0),
  );

  protected unitOf(supplyId: string): string {
    return this.inStock().find((supply) => supply.id === supplyId)?.unit ?? '';
  }

  protected addSupply(): void {
    this.field()
      .supplies()
      .value.update((items) => [...items, { supplyId: '', quantity: '' }]);
  }

  protected removeSupply(index: number): void {
    this.field()
      .supplies()
      .value.update((items) => items.filter((_, position) => position !== index));
    this.fillQuarantineDays();
  }

  // Lấy số ngày lớn nhất trong các thuốc đã chọn. Người dùng tự sửa rồi thì giữ nguyên
  protected fillQuarantineDays(): void {
    const quarantineDays = this.field().quarantineDays();
    if (quarantineDays.dirty()) return;
    const chosen = this.field()
      .supplies()
      .value()
      .map(({ supplyId }) => supplyId);
    const days = this.inStock()
      .filter(({ id }) => chosen.includes(id))
      .map((supply) => supply.quarantineDays ?? 0);
    quarantineDays.value.set(Math.max(0, ...days) || null);
  }
}
