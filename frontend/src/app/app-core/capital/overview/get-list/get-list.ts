import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { CapitalService } from '~/shared/capital/capital.service';
import { DueBadge, SOON_DAYS } from '~/shared/due-badge/due-badge';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { saveFile } from '~/shared/save-file';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { FundSummary } from '../module/fund-summary/fund-summary';
import { Members } from '../module/members/members';
import { OverviewService } from '../overview.service';

// Tài chính, thẻ Tổng quan: chỉ những con số chính. Chi tiết nằm ở Sổ ghi và Nợ (Hy chốt 29/12/2026).
// Mọi số tổng do BE tính
@Component({
  imports: [DueBadge, FundSummary, Icon, Members, PeriodPicker, RouterLink, StatCards, VndPipe],
  selector: 'app-capital-overview',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly capitalService = inject(CapitalService);
  private readonly overviewService = inject(OverviewService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.capital;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('capital.ledger', 'create'));
  protected readonly summary = this.capitalService.getSummary();
  private readonly loans = this.capitalService.getLoans();
  protected readonly errorMessage = computed(() => {
    const error = this.summary.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  // Khoản vay gần hạn nhất, chỉ khi còn từ 30 ngày trở xuống
  protected readonly nextDue = computed(() => {
    for (const loan of this.loans.hasValue() ? this.loans.value() : []) {
      const { daysLeft } = loan;
      if (Number(loan.left) > 0 && daysLeft !== null && daysLeft <= SOON_DAYS) {
        return { ...loan, daysLeft };
      }
    }
    return undefined;
  });

  protected readonly cards = computed<StatCard[]>(() => {
    if (!this.summary.hasValue()) return [];
    const { loanLeft, depositLeft, advanceLeft } = this.summary.value();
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
  protected readonly month = this.capitalService.getMonth(this.period);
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

  protected readonly isExporting = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async exportMonth(): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isExporting()) return;
    this.isExporting.set(true);
    this.actionError.set(undefined);
    const period = this.period();
    try {
      // Bước 2: Lấy file rồi lưu về máy: Tai-chinh-2026-12.xlsx
      const file = await this.overviewService.export(period);
      saveFile(file, `${this.text.fileName}-${period.from.slice(0, 7)}.xlsx`);
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isExporting.set(false);
    }
  }
}
