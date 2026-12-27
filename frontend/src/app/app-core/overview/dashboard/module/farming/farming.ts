import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { shortDate } from '~/shared/vn-time';

import { FarmingSummary } from '../../dashboard.type';

// Lô đang cách ly thuốc và vài dòng nhật ký canh tác mới nhất
@Component({
  imports: [Icon, QuantityPipe, RouterLink],
  selector: 'app-dashboard-farming',
  styleUrl: './farming.scss',
  templateUrl: './farming.html',
})
export class Farming {
  readonly farming = input.required<FarmingSummary>();

  protected readonly text = VI.overview.farming;
  protected readonly kinds = VI.farmLogs.kinds;
  protected readonly shortDate = shortDate;
}
