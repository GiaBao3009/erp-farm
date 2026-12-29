import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { CapitalService } from '~/shared/capital/capital.service';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { StatCard, StatCards } from '~/shared/stat-cards/stat-cards';
import { VndPipe } from '~/shared/vnd-pipe';

import { Bill, Bills } from '../module/bills/bills';
import { Lenders } from '../module/lenders/lenders';
import { Loans } from '../module/loans/loans';
import { PayablesService } from '../payables.service';

// Hy chốt 29/12/2026: mọi khoản nợ nằm một chỗ. Khoản vay, tiền đất, vật tư mua chịu, tiền túi.
// Số còn lại do BE tính. Khoản trả xong thì gấp lại
@Component({
  imports: [Bills, EmptyState, Icon, Lenders, Loans, RouterLink, StatCards, VndPipe],
  selector: 'app-payables-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly capitalService = inject(CapitalService);
  private readonly vnd = new VndPipe();

  protected readonly text = VI.payables;
  protected readonly capitalText = VI.capital;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('capital.payables', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('capital.payables', 'update'));
  protected readonly canRepay = computed(() => this.auth.can('capital.ledger', 'create'));
  // Chỉ có quyền Còn phải trả thì không thấy khoản vay
  private readonly canViewLoans = computed(() => this.auth.can('capital.ledger', 'view'));

  private readonly payables = inject(PayablesService).getPayables();
  private readonly summary = this.capitalService.getSummary(this.canViewLoans);
  private readonly loans = this.capitalService.getLoans(this.canViewLoans);

  protected readonly errorMessage = computed(() => {
    const error = this.payables.error() ?? this.summary.error() ?? this.loans.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly isLoading = computed(
    () => !this.payables.hasValue() || this.summary.isLoading() || this.loans.isLoading(),
  );

  private readonly bills = computed<Bill[]>(() =>
    (this.payables.hasValue() ? this.payables.value().items : []).map((payable) => ({
      ...payable,
      isPaid: Number(payable.left) === 0,
      hasPaid: Number(payable.paid) > 0,
    })),
  );
  protected readonly openBills = computed(() => this.bills().filter(({ isPaid }) => !isPaid));
  protected readonly paidBills = computed(() => this.bills().filter(({ isPaid }) => isPaid));

  private readonly allLoans = computed(() =>
    this.loans.value().map((loan) => ({ ...loan, isPaid: Number(loan.left) <= 0 })),
  );
  protected readonly openLoans = computed(() => this.allLoans().filter(({ isPaid }) => !isPaid));
  protected readonly paidLoans = computed(() => this.allLoans().filter(({ isPaid }) => isPaid));

  // Trả gốc mà không chọn khoản vay thì chỉ trừ vào tổng. Chỉ so để nhắc, không hiện số này
  protected readonly hasUnlinkedRepayment = computed(() => {
    const sum = (items: readonly { repaid: string }[]) =>
      items.reduce((total, { repaid }) => total + Number(repaid), 0);
    return sum(this.lenders()) > sum(this.allLoans());
  });

  protected readonly paidCount = computed(() => this.paidBills().length + this.paidLoans().length);
  protected readonly memberDebts = computed(() =>
    this.summary.hasValue() ? this.summary.value().memberDebts : [],
  );
  protected readonly lenders = computed(() =>
    this.summary.hasValue() ? this.summary.value().lenders : [],
  );
  protected readonly isEmpty = computed(
    () => this.bills().length + this.allLoans().length + this.memberDebts().length === 0,
  );

  protected readonly cards = computed<StatCard[]>(() => {
    const summary = this.summary.hasValue() ? this.summary.value() : undefined;
    const cards: { amount: string; card: Omit<StatCard, 'value'> }[] = [
      {
        amount: summary?.loanLeft ?? '0',
        card: {
          label: this.capitalText.loanLeft,
          note: this.capitalText.loanLeftNote,
          icon: 'finance',
          tone: 'danger',
        },
      },
      {
        amount: this.payables.hasValue() ? this.payables.value().left : '0',
        card: {
          label: this.text.bills,
          note: this.text.billsNote,
          icon: 'date',
          tone: 'warning',
        },
      },
      {
        amount: summary?.memberAdvanceLeft ?? '0',
        card: {
          label: this.capitalText.memberAdvanceLeft,
          note: this.capitalText.memberAdvanceNote,
          icon: 'people',
          tone: 'info',
        },
      },
    ];
    return cards
      .filter(({ amount }) => Number(amount) !== 0)
      .map(({ amount, card }) => ({ ...card, value: this.vnd.transform(amount) }));
  });
}
