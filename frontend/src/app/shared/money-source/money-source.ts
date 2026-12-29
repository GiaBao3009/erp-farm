import { Component, input } from '@angular/core';
import { FieldTree, FormField, required, schema, validate } from '@angular/forms/signals';

import { FieldError } from '../field-error/field-error';
import { VI } from '../i18n/vi';

// Tiền lấy từ đâu: tiền mặt, ngân hàng, người góp vốn trả hộ, mua chịu (chỉ ở phiếu nhập kho)
export type PaidFrom = 'cash' | 'bank' | 'member' | 'credit';

export interface MoneySource {
  paidFrom: PaidFrom;
  // Tên người trả hộ, trống khi là tiền của vườn
  payer: string;
}

export const OWN_MONEY: readonly PaidFrom[] = ['cash', 'bank'];
export const ANY_MONEY: readonly PaidFrom[] = [...OWN_MONEY, 'member'];

export const NO_SOURCE: MoneySource = { paidFrom: 'bank', payer: '' };

export const moneySourceSchema = schema<MoneySource>((path) => {
  required(path.payer, {
    message: VI.common.required,
    when: ({ valueOf }) => valueOf(path.paidFrom) === 'member',
  });
  validate(path.payer, ({ value }) =>
    value().length > 100 ? { kind: 'long', message: VI.moneySource.payerTooLong } : undefined,
  );
});

// Đổi từ Người trả hộ sang chỗ khác thì bỏ tên đã gõ
export function toMoneySource({ paidFrom, payer }: MoneySource): MoneySource {
  return { paidFrom, payer: paidFrom === 'member' ? payer : '' };
}

// "Tiền mặt", "Ngân hàng", "Bình trả hộ"
export function moneySourceText({ paidFrom, payer }: MoneySource): string {
  return paidFrom === 'member' ? `${payer} ${VI.moneySource.paidBy}` : VI.moneySource[paidFrom];
}

// Chọn tiền từ đâu, kèm tên người trả hộ
@Component({
  imports: [FieldError, FormField],
  selector: 'app-money-source',
  styleUrl: './money-source.scss',
  templateUrl: './money-source.html',
})
export class MoneySourceField {
  readonly field = input.required<FieldTree<MoneySource>>();
  readonly options = input<readonly PaidFrom[]>(ANY_MONEY);
  readonly label = input<string>(VI.moneySource.label);
  // Gợi ý tên đã ghi, để một người không thành hai tên
  readonly names = input<readonly string[]>([]);

  protected readonly text = VI.moneySource;
}
