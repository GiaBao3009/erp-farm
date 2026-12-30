import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';

import { AreaLink } from '../../dashboard.type';

// Màu ô biểu tượng, để liếc là nhận ra mục
const TONES: Partial<Record<IconName, string>> = {
  finance: 'warning',
  camera: 'info',
};

// Đầu trang Tổng quan trên điện thoại: 3 con số và hàng biểu tượng mở các mục.
// Máy tính và máy tính bảng không hiện khối này.
@Component({
  imports: [Icon, RouterLink],
  selector: 'app-dashboard-phone-summary',
  styleUrl: './phone-summary.scss',
  templateUrl: './phone-summary.html',
})
export class PhoneSummary {
  // null là không có quyền xem
  readonly peopleCount = input.required<number | null>();
  readonly lateCount = input.required<number>();
  readonly lowSupplyCount = input.required<number | null>();
  readonly areas = input.required<readonly AreaLink[]>();

  protected readonly text = VI.overview.phone;
  protected readonly tones = TONES;
}
