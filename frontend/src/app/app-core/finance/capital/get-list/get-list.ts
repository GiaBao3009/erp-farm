import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { MoneyItem, MoneyList } from '~/shared/money-list/money-list';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { VndPipe } from '~/shared/vnd-pipe';

import { CapitalService } from '../capital.service';
import { CAPITAL_KINDS, CapitalKind } from '../capital.type';

// Thu chi vốn: nợ gốc còn lại, tổng từng loại, các khoản đã ghi. Mọi số tổng do BE tính
@Component({
  imports: [EmptyState, FormField, Icon, MoneyList, RouterLink, StatCards, VndPipe],
  selector: 'app-capital-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly capitalService = inject(CapitalService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.capital;
  protected readonly common = VI.common;
  protected readonly kinds = CAPITAL_KINDS;
  protected readonly canCreate = computed(() => this.auth.can('finance.capital', 'create'));
  protected readonly canDelete = computed(() => this.auth.can('finance.capital', 'delete'));

  // Đổi loại thì về trang 1
  protected readonly kind = signal<CapitalKind | ''>('');
  protected readonly kindField = form(this.kind);
  protected readonly page = linkedSignal({ source: this.kind, computation: () => 1 });
  protected readonly summary = this.capitalService.getSummary();
  protected readonly entries = this.capitalService.getEntries(this.kind, this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.summary.error() ?? this.entries.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.summary.hasValue()) return [];
    const { loanLeft, depositLeft, advanceLeft } = this.summary.value();
    return [
      {
        label: this.text.loanLeft,
        value: this.vnd.transform(loanLeft),
        note: this.text.loanLeftNote,
        icon: 'finance',
        tone: 'danger',
      },
      {
        label: this.text.depositLeft,
        value: this.vnd.transform(depositLeft),
        note: this.text.depositLeftNote,
        icon: 'receive',
        tone: 'success',
      },
      {
        label: this.text.advanceLeft,
        value: this.vnd.transform(advanceLeft),
        note: this.text.advanceLeftNote,
        icon: 'issue',
        tone: 'warning',
      },
    ];
  });
  // Đủ 10 loại theo thứ tự cố định, loại chưa ghi thì là 0
  protected readonly totals = computed(() => {
    const totals = this.summary.hasValue() ? this.summary.value().totals : [];
    return this.kinds.map((kind) => ({
      kind,
      amount: totals.find((total) => total.kind === kind)?.amount ?? '0',
    }));
  });
  protected readonly items = computed<MoneyItem[]>(() =>
    this.entries.hasValue()
      ? this.entries.value().items.map((entry) => ({
          id: entry.id,
          date: entry.enteredOn,
          title: `${this.text.kinds[entry.kind]}: ${entry.party}`,
          detail: entry.note,
          amount: entry.amount,
        }))
      : [],
  );
  protected readonly hasMore = computed(
    () => this.entries.hasValue() && this.entries.value().hasMore,
  );

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.capitalService.remove(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại tổng và danh sách
      this.isBusy.set(false);
      this.summary.reload();
      this.entries.reload();
    }
  }
}
