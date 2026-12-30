import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

import { Suggestion } from '../../dashboard.type';

// Việc nên làm theo Cẩm nang trên điện thoại, mỗi đồi một việc. Bấm một dòng là mở phiếu giao việc
@Component({
  imports: [Icon, RouterLink],
  selector: 'app-dashboard-phone-suggestions',
  styleUrl: './phone-suggestions.scss',
  templateUrl: './phone-suggestions.html',
})
export class PhoneSuggestions {
  readonly suggestions = input.required<Suggestion[]>();
  // Không giao việc được thì bấm vào chỉ mở Cẩm nang
  readonly canAssign = input.required<boolean>();

  protected readonly text = VI.overview.phone;
}
