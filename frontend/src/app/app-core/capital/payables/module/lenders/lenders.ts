import { Component, input } from '@angular/core';

import { CapitalSummary } from '~/shared/capital/capital.type';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { VndPipe } from '~/shared/vnd-pipe';

// Tổng theo từng người hoặc ngân hàng cho vay
@Component({
  imports: [Icon, VndPipe],
  selector: 'app-payables-lenders',
  templateUrl: './lenders.html',
})
export class Lenders {
  readonly lenders = input.required<CapitalSummary['lenders']>();

  protected readonly text = VI.capital;
}
