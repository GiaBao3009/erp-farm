import { Component, computed, input } from '@angular/core';

import {
  CapitalKind,
  CapitalSummary,
  INCOME_KINDS,
  SPENDING_KINDS,
} from '~/shared/capital/capital.type';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { VndPipe } from '~/shared/vnd-pipe';

interface FundPart {
  label: string;
  amount: string;
}

// Tiền còn trong quỹ thật to. Tiền vào từ đâu, tiền ra vào việc gì thì bấm mới mở
@Component({
  imports: [Icon, VndPipe],
  selector: 'app-capital-fund-summary',
  styleUrl: './fund-summary.scss',
  templateUrl: './fund-summary.html',
})
export class FundSummary {
  readonly summary = input.required<CapitalSummary>();

  protected readonly text = VI.capital;
  protected readonly source = VI.moneySource;

  protected readonly groups = computed(() => {
    const { farmCost } = this.summary();
    const farm: FundPart = { label: this.text.farmCost, amount: farmCost };
    const income = this.parts(INCOME_KINDS);
    const spending = [...this.parts(SPENDING_KINDS), farm].filter(({ amount }) => Number(amount));
    // Hai bên dùng chung một thước, thanh dài nhất là khoản lớn nhất
    const largest = Math.max(1, ...[...income, ...spending].map(({ amount }) => Number(amount)));
    return [
      { key: 'income', title: this.text.income, parts: sorted(income) },
      { key: 'spending', title: this.text.spending, parts: sorted(spending) },
    ].map((group) => ({
      ...group,
      // Bề ngang thanh chỉ để nhìn, không phải số liệu
      parts: group.parts.map((part) => ({
        ...part,
        width: Math.max(1, (Number(part.amount) / largest) * 100),
      })),
    }));
  });

  // Loại chưa ghi khoản nào thì không hiện
  private parts(kinds: readonly CapitalKind[]): FundPart[] {
    return this.summary()
      .totals.filter(({ kind }) => kinds.includes(kind))
      .map(({ kind, amount }) => ({ label: this.text.kinds[kind], amount }));
  }
}

// Khoản lớn đứng trước
function sorted(parts: FundPart[]): FundPart[] {
  return [...parts].sort((a, b) => Number(b.amount) - Number(a.amount));
}
