import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { form, FormField } from '@angular/forms/signals';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { MoneyItem, MoneyList } from '~/shared/money-list/money-list';
import { moneySourceText } from '~/shared/money-source/money-source';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { saveFile } from '~/shared/save-file';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { LedgerService } from '../ledger.service';
import { CAPITAL_KINDS, CapitalEntry, CapitalKind, TRANSFER_KINDS } from '../ledger.type';
import { FundSummary } from '../module/fund-summary/fund-summary';
import { Loans } from '../module/loans/loans';
import { Parties } from '../module/parties/parties';

// Tài chính: tiền còn trong quỹ, vào ra từng tháng, ai góp, còn nợ ai, các khoản đã ghi. Mọi số tổng do BE tính
@Component({
  imports: [
    EmptyState,
    FormField,
    FundSummary,
    Icon,
    Loans,
    MoneyList,
    Parties,
    PeriodPicker,
    RouterLink,
    StatCards,
    VndPipe,
  ],
  selector: 'app-ledger-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly ledgerService = inject(LedgerService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.capital;
  protected readonly common = VI.common;
  protected readonly kinds = CAPITAL_KINDS;
  protected readonly canCreate = computed(() => this.auth.can('capital.ledger', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('capital.ledger', 'update'));
  protected readonly canDelete = computed(() => this.auth.can('capital.ledger', 'delete'));

  // Đổi loại thì về trang 1
  protected readonly kind = signal<CapitalKind | ''>('');
  protected readonly kindField = form(this.kind);
  protected readonly page = linkedSignal({ source: this.kind, computation: () => 1 });
  protected readonly summary = this.ledgerService.getSummary();
  protected readonly loans = this.ledgerService.getLoans();
  protected readonly entries = this.ledgerService.getEntries(this.kind, this.page);
  protected readonly errorMessage = computed(() => {
    const error = this.summary.error() ?? this.entries.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.summary.hasValue()) return [];
    const { loanLeft, memberAdvanceLeft, depositLeft, advanceLeft } = this.summary.value();
    const cards: { amount: string; card: Omit<StatCard, 'value'> }[] = [
      {
        amount: loanLeft,
        card: {
          label: this.text.loanLeft,
          note: this.text.loanLeftNote,
          icon: 'finance',
          tone: 'danger',
        },
      },
      {
        amount: memberAdvanceLeft,
        card: {
          label: this.text.memberAdvanceLeft,
          note: this.text.memberAdvanceNote,
          icon: 'people',
          tone: 'warning',
        },
      },
      {
        amount: depositLeft,
        card: {
          label: this.text.depositLeft,
          note: this.text.depositLeftNote,
          icon: 'receive',
          tone: 'success',
        },
      },
      {
        amount: advanceLeft,
        card: {
          label: this.text.advanceLeft,
          note: this.text.advanceLeftNote,
          icon: 'issue',
          tone: 'warning',
        },
      },
    ];
    return cards
      .filter(({ amount }) => Number(amount) !== 0)
      .map(({ amount, card }) => ({ ...card, value: this.vnd.transform(amount) }));
  });

  // Tiền vào ra của tháng đang chọn, cũng là tháng của file Excel
  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly date = signal(vnToday());
  private readonly period = computed(() => periodOf(this.unit(), this.date()));
  protected readonly month = this.ledgerService.getMonth(this.period);
  protected readonly flow = computed(() => {
    if (!this.month.hasValue()) return [];
    const { opening, income, spending, closing } = this.month.value();
    const isNow = vnToday() <= this.period().to;
    return [
      { label: this.text.opening, amount: opening, tone: '' },
      { label: this.text.income, amount: income, tone: 'flow--income' },
      { label: this.text.spending, amount: spending, tone: 'flow--spending' },
      { label: isNow ? this.text.closingNow : this.text.closing, amount: closing, tone: '' },
    ];
  });

  protected readonly items = computed<MoneyItem[]>(() =>
    this.entries.hasValue()
      ? this.entries.value().items.map((entry) => ({
          id: entry.id,
          date: entry.enteredOn,
          ...entryText(entry),
          amount: entry.amount,
          editLink: this.canUpdate() ? `/capital/ledger/process/${entry.id}` : undefined,
        }))
      : [],
  );
  protected readonly hasMore = computed(
    () => this.entries.hasValue() && this.entries.value().hasMore,
  );

  protected readonly isBusy = signal(false);
  protected readonly isExporting = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async remove(id: string): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Xóa
      await this.ledgerService.remove(id);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại tổng và danh sách
      this.isBusy.set(false);
      this.summary.reload();
      this.month.reload();
      this.entries.reload();
      this.loans.reload();
    }
  }

  protected async exportMonth(): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.isExporting.set(true);
    this.actionError.set(undefined);
    const period = this.period();
    try {
      // Bước 2: Lấy file rồi lưu về máy: Tai-chinh-2026-12.xlsx
      const file = await this.ledgerService.export(period);
      saveFile(file, `${this.text.fileName}-${period.from.slice(0, 7)}.xlsx`);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
      this.isExporting.set(false);
    }
  }
}

// Rút, nộp tiền thì tên loại đã nói đủ. Khoản khác thì có tên người và tiền từ đâu
function entryText(entry: CapitalEntry): { title: string; detail: string } {
  const title = VI.capital.kinds[entry.kind];
  if (TRANSFER_KINDS.some((kind) => kind === entry.kind)) return { title, detail: entry.note };
  return {
    title: `${title}: ${entry.party}`,
    detail: [moneySourceText(entry), entry.note].filter(Boolean).join(' · '),
  };
}
