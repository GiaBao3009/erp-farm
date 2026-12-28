import { DatePipe } from '@angular/common';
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

import {
  LastSpray,
  repeatedGroups,
  SuppliesUsed,
  SupplyOption,
  supplyPhotoUrl,
} from '~/shared/farm-work';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { DECIMAL_PATTERN, parseDecimal } from '~/shared/number-input';
import { Photo } from '~/shared/photo/photo';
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

// Số ngày cách ly lớn nhất trong các thuốc đã chọn, null là không có
export function longestQuarantine(
  supplies: readonly SupplyOption[],
  chosen: readonly { supplyId: string }[],
): number | null {
  const days = supplies
    .filter(({ id }) => chosen.some(({ supplyId }) => supplyId === id))
    .map(({ quarantineDays }) => quarantineDays ?? 0);
  return Math.max(0, ...days) || null;
}

// Các ô nhập vật tư đã dùng và số ngày cách ly. Dùng ở form nhật ký và khi bấm Xong việc
@Component({
  imports: [DatePipe, FieldError, FormField, Photo, QuantityPipe],
  selector: 'app-supplies-used',
  styleUrl: './supplies-used.scss',
  templateUrl: './supplies-used.html',
})
export class SuppliesUsedField {
  readonly field = input.required<FieldTree<SuppliesForm>>();
  readonly supplies = input.required<readonly SupplyOption[]>();
  readonly hasQuarantine = input.required<boolean>();
  readonly hint = input<string>(VI.farmLogs.suppliesHint);
  // Lần phun trước ở các đồi sắp làm, để nhắc khi trùng nhóm thuốc
  readonly lastSprays = input<readonly LastSpray[]>([]);
  // Đang giao việc: chỉ là dự kiến, chưa trừ kho
  readonly isPlan = input(false);

  protected readonly text = VI.farmLogs;
  protected readonly photoUrl = supplyPhotoUrl;
  // Nông cụ, máy dùng xong vẫn còn nên không trừ ở đây. Lúc giao việc thì kho hết cũng chọn được,
  // lúc trừ kho chỉ hiện loại còn hàng và loại đã điền sẵn
  protected readonly choices = computed(() => {
    const chosen = this.field()
      .supplies()
      .value()
      .map(({ supplyId }) => supplyId);
    return this.supplies().filter(
      ({ id, category, quantity }) =>
        category !== 'tool' && (this.isPlan() || Number(quantity) > 0 || chosen.includes(id)),
    );
  });
  protected readonly repeated = computed(() =>
    repeatedGroups(
      this.field()
        .supplies()
        .value()
        .flatMap(({ supplyId }) => this.find(supplyId) ?? []),
      this.lastSprays(),
    ),
  );

  protected find(supplyId: string): SupplyOption | undefined {
    return this.supplies().find((supply) => supply.id === supplyId);
  }

  protected unitOf(supplyId: string): string {
    return this.find(supplyId)?.unit ?? '';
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
    quarantineDays.value.set(longestQuarantine(this.supplies(), this.field().supplies().value()));
  }
}
