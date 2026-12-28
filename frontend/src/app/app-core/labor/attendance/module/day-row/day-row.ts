import { DatePipe } from '@angular/common';
import { Component, computed, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { DayState, dayState } from '~/shared/day-state';
import { supplyPhotoUrl } from '~/shared/farm-work';
import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';
import { Photo } from '~/shared/photo/photo';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { taskPhotoUrl } from '../../attendance.service';
import { AttendanceEntry, DayItem } from '../../attendance.type';

const STATE_BADGES: Record<DayState, string> = {
  waiting: 'badge--neutral',
  working: 'badge--working',
  left: 'badge--info',
  done: 'badge--success',
};

// Một người trong danh sách ngày: làm gì, ở đâu, từ ngày tới ngày, giờ vào và về
@Component({
  imports: [DatePipe, HillPipe, Icon, InitialPipe, Photo, QuantityPipe, RouterLink],
  selector: 'app-attendance-day-row',
  styleUrl: './day-row.scss',
  templateUrl: './day-row.html',
})
export class DayRow {
  readonly item = input.required<DayItem>();
  // Bảng đã chia cột theo tình trạng nên không hiện nhãn nữa
  readonly showState = input.required<boolean>();
  // Hôm nay thì bấm vào, về. Ngày đã qua thì chỉ ghi bù bằng tay
  readonly isToday = input.required<boolean>();
  readonly isPast = input.required<boolean>();
  readonly canCreate = input.required<boolean>();
  readonly canUpdate = input.required<boolean>();
  readonly canSeeMoney = input.required<boolean>();
  readonly isBusy = input.required<boolean>();

  readonly checkedIn = output<void>();
  readonly checkedOut = output<void>();
  readonly doneChanged = output<boolean>();
  readonly timeOpened = output<AttendanceEntry | undefined>();

  protected readonly text = VI.attendance;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly state = computed(() => dayState(this.item()));
  protected readonly stateBadge = computed(() => STATE_BADGES[this.state()]);
  protected readonly supplyPhotoUrl = supplyPhotoUrl;
  protected readonly photoUrl = computed(() => taskPhotoUrl(this.item().photoId, true));
  protected readonly largePhotoUrl = computed(() => taskPhotoUrl(this.item().photoId, false));
  protected readonly isPhotoOpen = signal(false);
  protected readonly isEditable = computed(() => this.canUpdate() && this.item().status !== 'paid');
}
