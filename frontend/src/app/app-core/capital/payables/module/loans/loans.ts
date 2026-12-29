import { DatePipe } from '@angular/common';
import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { Loan } from '~/shared/capital/capital.type';
import { DueBadge } from '~/shared/due-badge/due-badge';
import { VI } from '~/shared/i18n/vi';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VndPipe } from '~/shared/vnd-pipe';

// Các khoản vay, BE xếp khoản gần đáo hạn đứng đầu: còn nợ bao nhiêu, ngày đáo hạn, nút trả gốc
@Component({
  imports: [DatePipe, DueBadge, QuantityPipe, RouterLink, VndPipe],
  selector: 'app-payables-loans',
  styleUrl: './loans.scss',
  templateUrl: './loans.html',
})
export class Loans {
  readonly loans = input.required<readonly (Loan & { isPaid: boolean })[]>();
  readonly canRepay = input.required<boolean>();

  protected readonly text = VI.capital;
  protected readonly paidUp = VI.payables.paidUp;
}
