import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import {
  apply,
  form,
  FormField,
  FormRoot,
  hidden,
  pattern,
  required,
  validate,
} from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { CapitalService } from '~/shared/capital/capital.service';
import {
  CapitalKind,
  INCOME_KINDS,
  SPENDING_KINDS,
  TRANSFER_KINDS,
} from '~/shared/capital/capital.type';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import {
  ANY_MONEY,
  MoneySource,
  MoneySourceField,
  moneySourceSchema,
  NO_SOURCE,
  OWN_MONEY,
  toMoneySource,
} from '~/shared/money-source/money-source';
import {
  decimalInputText,
  MONEY_PATTERN,
  moneyInputText,
  parseDecimal,
  parseMoney,
} from '~/shared/number-input';
import { createRequestId } from '~/shared/request-id';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';
import { VndPipe } from '~/shared/vnd-pipe';

import { LedgerService } from '../ledger.service';
import { CapitalInput } from '../ledger.type';

// 8 hoặc 8,5 hoặc 12,25
const RATE_PATTERN = /^\s*\d{1,3}([.,]\d{1,2})?\s*$/;
// Những loại người góp vốn trả hộ bằng tiền túi được, giống BE
const MEMBER_CAN_PAY: readonly string[] = [
  'land_purchase',
  'asset_purchase',
  'loan_interest',
  'loan_repayment',
  'supplier_payment',
];

interface CapitalForm {
  kind: CapitalKind | '';
  // Chỉ dùng khi trả nợ gốc, trống là không rõ khoản nào
  loanId: string;
  party: string;
  amount: string;
  enteredOn: string;
  dueOn: string;
  annualRate: string;
  note: string;
  source: MoneySource;
}

// Ghi một khoản thu chi vốn, hoặc sửa khoản đã ghi
@Component({
  imports: [FieldError, FormField, FormRoot, MoneySourceField, RouterLink, VndPipe],
  selector: 'app-ledger-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly ledgerService = inject(LedgerService);
  private readonly capitalService = inject(CapitalService);
  // Gửi lại sau khi mất sóng thì dùng cùng mã, máy chủ không ghi thêm
  private readonly requestId = createRequestId();

  // Lấy từ URL. `id` trống là ghi khoản mới, `loan` là khoản vay vừa bấm Trả gốc
  readonly id = input<string>();
  readonly loan = input<string>();

  protected readonly text = VI.capital;
  protected readonly common = VI.common;
  protected readonly today = vnToday();
  protected readonly saved = this.ledgerService.getEntry(this.id);
  protected readonly loadError = computed(() => {
    const error = this.saved.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  // Trả tiền mua chịu chỉ ghi được ở Còn phải trả, nên chỉ hiện khi đang sửa khoản đó
  protected readonly kindGroups = computed(() => {
    const isSupplier = this.saved.hasValue() && this.saved.value().kind === 'supplier_payment';
    const spending = SPENDING_KINDS.filter((kind) => isSupplier || kind !== 'supplier_payment');
    return [
      { label: this.text.income, kinds: INCOME_KINDS },
      { label: this.text.spending, kinds: spending },
      { label: this.text.transfer, kinds: TRANSFER_KINDS },
    ];
  });
  private readonly summary = this.capitalService.getSummary();
  protected readonly parties = computed(() => {
    if (!this.summary.hasValue()) return [];
    const { members, lenders, memberDebts } = this.summary.value();
    return [...new Set([...members, ...lenders, ...memberDebts].map(({ name }) => name))];
  });
  protected readonly allLoans = this.capitalService.getLoans();
  // Khoản đã trả hết chỉ hiện khi đang sửa lần trả của khoản đó
  protected readonly loans = computed(() => {
    const chosen = this.capitalForm.loanId().value();
    return this.allLoans.value().filter(({ id, left }) => Number(left) > 0 || id === chosen);
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly capitalForm = form(
    linkedSignal<CapitalForm>(() =>
      this.saved.hasValue() ? toForm(this.saved.value()) : this.newForm(),
    ),
    (path) => {
      required(path.kind, { message: VI.common.required });
      hidden(path.loanId, { when: ({ valueOf }) => valueOf(path.kind) !== 'loan_repayment' });
      // Chọn khoản vay rồi thì lấy tên của khoản đó. Rút, nộp tiền thì không có tên
      hidden(path.party, {
        when: ({ valueOf }) => {
          const kind = valueOf(path.kind);
          return isTransfer(kind) || (kind === 'loan_repayment' && valueOf(path.loanId) !== '');
        },
      });
      required(path.party, { message: VI.common.required });
      required(path.amount, { message: VI.common.required });
      pattern(path.amount, MONEY_PATTERN, { message: VI.common.moneyInvalid });
      required(path.enteredOn, { message: VI.common.required });
      validate(path.enteredOn, ({ value }) =>
        value() > this.today ? { kind: 'future', message: VI.capital.dateInvalid } : undefined,
      );
      hidden(path.dueOn, { when: ({ valueOf }) => valueOf(path.kind) !== 'loan' });
      validate(path.dueOn, ({ value, valueOf }) =>
        value() && value() < valueOf(path.enteredOn)
          ? { kind: 'early', message: VI.capital.dueInvalid }
          : undefined,
      );
      hidden(path.annualRate, { when: ({ valueOf }) => valueOf(path.kind) !== 'loan' });
      pattern(path.annualRate, RATE_PATTERN, { message: VI.capital.rateInvalid });
      hidden(path.source, { when: ({ valueOf }) => isTransfer(valueOf(path.kind)) });
      apply(path.source, moneySourceSchema);
      validate(path.source.paidFrom, ({ value, valueOf }) =>
        value() === 'member' && !MEMBER_CAN_PAY.includes(valueOf(path.kind))
          ? { kind: 'member', message: VI.capital.sourceInvalid }
          : undefined,
      );
    },
    submission(this.serverError, () => this.save()),
  );
  protected readonly kind = computed(() => this.capitalForm.kind().value());
  protected readonly tip = computed(() => {
    const tips: Partial<Record<CapitalKind | '', string>> = this.text.tips;
    return tips[this.kind()];
  });
  protected readonly sources = computed(() =>
    MEMBER_CAN_PAY.includes(this.kind()) ? ANY_MONEY : OWN_MONEY,
  );
  protected readonly sourceLabel = computed(() =>
    INCOME_KINDS.some((kind) => kind === this.kind()) ? this.text.moneyInto : VI.moneySource.label,
  );

  private newForm(): CapitalForm {
    const loanId = this.loan() ?? '';
    return {
      kind: loanId ? 'loan_repayment' : '',
      loanId,
      party: '',
      amount: '',
      enteredOn: this.today,
      dueOn: '',
      annualRate: '',
      note: '',
      source: NO_SOURCE,
    };
  }

  private async save(): Promise<void> {
    const { kind, source, ...value } = this.capitalForm().value();
    if (!kind) return;
    const isLoan = kind === 'loan';
    const loanId = kind === 'loan_repayment' ? value.loanId : '';
    const loan = this.allLoans.value().find(({ id }) => id === loanId);
    const entry: CapitalInput = {
      kind,
      requestId: this.requestId,
      party: loan?.party ?? value.party,
      loanId: loanId || null,
      amount: parseMoney(value.amount),
      enteredOn: value.enteredOn,
      dueOn: (isLoan && value.dueOn) || null,
      annualRate: isLoan && value.annualRate.trim() ? parseDecimal(value.annualRate) : null,
      note: value.note,
      ...(isTransfer(kind) ? NO_SOURCE : toMoneySource(source)),
    };
    // Bước 1: Lưu
    const id = this.id();
    if (id) await this.ledgerService.update(id, entry);
    else await this.ledgerService.create(entry);
    // Bước 2: Về Tài chính để thấy tổng mới
    await this.router.navigateByUrl('/capital/ledger/get-list');
  }
}

function isTransfer(kind: CapitalKind | ''): boolean {
  return TRANSFER_KINDS.some((transfer) => transfer === kind);
}

function toForm(entry: CapitalInput): CapitalForm {
  const { kind, party, enteredOn, note, paidFrom, payer } = entry;
  return {
    kind,
    party,
    enteredOn,
    note,
    loanId: entry.loanId ?? '',
    amount: moneyInputText(entry.amount),
    dueOn: entry.dueOn ?? '',
    annualRate: decimalInputText(entry.annualRate),
    source: { paidFrom, payer },
  };
}
