import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { apply, form, FormRoot } from '@angular/forms/signals';

import { FinishQuestion, SuppliesUsed, usesPesticide } from '~/shared/farm-work';
import { VI } from '~/shared/i18n/vi';
import {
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
  // Có sẵn một ô trống để không quên nhập. Không dùng gì thì bấm Bỏ
  protected readonly finishForm = form(
    linkedSignal<SuppliesForm>(() => ({
      supplies: this.supplies().some(
        ({ category, quantity }) => category !== 'tool' && Number(quantity) > 0,
      )
        ? [{ supplyId: '', quantity: '' }]
        : [],
      quarantineDays: null,
    })),
    (path) => apply(path, suppliesSchema),
    { submission: { action: async () => this.finish() } },
  );

  private finish(): void {
    this.finished.emit(toSuppliesUsed(this.finishForm().value(), this.hasQuarantine()));
  }
}
