import { DatePipe } from '@angular/common';
import { Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { dayState } from '../../attendance.store';
import { AttendanceEntry, DayItem, DayState } from '../../attendance.type';

const STATE_BADGES: Record<DayState, string> = {
  waiting: 'badge--neutral',
  working: 'badge--working',
  left: 'badge--info',
  done: 'badge--success',
};

// Một người trong danh sách ngày: làm gì, ở đâu, từ ngày tới ngày, giờ vào và về
@Component({
  imports: [DatePipe, Icon, InitialPipe, RouterLink],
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
  protected readonly isEditable = computed(() => this.canUpdate() && this.item().status !== 'paid');
}
