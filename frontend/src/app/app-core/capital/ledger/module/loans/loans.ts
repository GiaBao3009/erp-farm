import { DatePipe } from '@angular/common';
import { Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { DueBadge } from '~/shared/due-badge/due-badge';
import { VI } from '~/shared/i18n/vi';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VndPipe } from '~/shared/vnd-pipe';

import { Loan } from '../../ledger.type';

// Các khoản vay chưa trả hết: còn nợ bao nhiêu, ngày đáo hạn, nút trả gốc
@Component({
  imports: [DatePipe, DueBadge, QuantityPipe, RouterLink, VndPipe],
  selector: 'app-ledger-loans',
  styleUrl: './loans.scss',
  templateUrl: './loans.html',
})
export class Loans {
  readonly loans = input.required<readonly Loan[]>();
  readonly canRepay = input.required<boolean>();

  protected readonly text = VI.capital;
  // Trả hết thì ẩn. BE xếp khoản gần đáo hạn đứng đầu
  protected readonly open = computed(() => this.loans().filter(({ left }) => Number(left) > 0));
}
