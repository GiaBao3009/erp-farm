import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { QuantityPipe } from '~/shared/quantity-pipe';

import { LowSupply } from '../../dashboard.type';

// Vật tư xuống dưới mức tối thiểu, chỉ hiện khi có
@Component({
  imports: [Icon, QuantityPipe, RouterLink],
  selector: 'app-dashboard-low-supplies',
  styleUrl: './low-supplies.scss',
  templateUrl: './low-supplies.html',
})
export class LowSupplies {
  readonly supplies = input.required<LowSupply[]>();

  protected readonly text = VI.overview.lowSupplies;
}
