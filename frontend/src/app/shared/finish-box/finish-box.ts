import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { apply, form, FormRoot } from '@angular/forms/signals';

import { FinishQuestion, SuppliesUsed, usesPesticide } from '~/shared/farm-work';
import { VI } from '~/shared/i18n/vi';
import { decimalInputText } from '~/shared/number-input';
import {
  longestQuarantine,
  SuppliesForm,
  suppliesSchema,
  SuppliesUsedField,
  toSuppliesUsed,
} from '~/shared/supplies-used/supplies-used';

// Người cuối của việc có phân thuốc bấm Xong việc: nhập lượng đã dùng rồi mới báo xong
@Component({
  imports: [FormRoot, SuppliesUsedField],
  selector: 'app-finish-box',
  styleUrl: './finish-box.scss',
  templateUrl: './finish-box.html',
})
export class FinishBox {
  readonly question = input.required<FinishQuestion>();
  readonly isBusy = input.required<boolean>();
  readonly error = input.required<string | undefined>();
  readonly finished = output<SuppliesUsed>();
  readonly closed = output<void>();

  protected readonly text = VI.farmLogs;
  protected readonly supplies = computed(() => this.question().supplies ?? []);
  protected readonly hasQuarantine = computed(() => usesPesticide(this.question().kind));
  protected readonly finishForm = form(
    linkedSignal<SuppliesForm>(() => firstValue(this.question())),
    (path) => apply(path, suppliesSchema),
    { submission: { action: async () => this.finish() } },
  );

  private finish(): void {
    this.finished.emit(toSuppliesUsed(this.finishForm().value(), this.hasQuarantine()));
  }
}

// Có lượng dự kiến thì điền sẵn để chỉ việc sửa. Không có thì để một ô trống cho khỏi quên,
// không dùng gì thì bấm Bỏ
function firstValue({ kind, supplies, planned }: FinishQuestion): SuppliesForm {
  if (planned.length === 0) {
    const hasStock = supplies?.some(
      ({ category, quantity }) => category !== 'tool' && Number(quantity) > 0,
    );
    return { supplies: hasStock ? [{ supplyId: '', quantity: '' }] : [], quarantineDays: null };
  }
  return {
    supplies: planned.map(({ supplyId, quantity }) => ({
      supplyId,
      quantity: decimalInputText(quantity),
    })),
    quarantineDays: usesPesticide(kind) ? longestQuarantine(supplies ?? [], planned) : null,
  };
}
