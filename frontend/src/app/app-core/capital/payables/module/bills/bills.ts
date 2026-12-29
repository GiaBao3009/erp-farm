import { DatePipe } from '@angular/common';
import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { DueBadge } from '~/shared/due-badge/due-badge';
import { VI } from '~/shared/i18n/vi';
import { VndPipe } from '~/shared/vnd-pipe';

import { Payable } from '../../payables.type';

export interface Bill extends Payable {
  isPaid: boolean;
  hasPaid: boolean;
}

// Tiền đất, vật tư mua chịu, việc khác: trả ai, còn nợ bao nhiêu, nút sửa, nút trả
@Component({
  imports: [DatePipe, DueBadge, RouterLink, VndPipe],
  selector: 'app-payables-bills',
  styleUrl: './bills.scss',
  templateUrl: './bills.html',
})
export class Bills {
  readonly payables = input.required<readonly Bill[]>();
  readonly canUpdate = input.required<boolean>();
  readonly canPay = input.required<boolean>();

  protected readonly text = VI.payables;
}
