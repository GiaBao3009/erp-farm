import { Component, computed, input, linkedSignal, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';
import { periodOf } from '~/shared/period';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { addDays, daysBetween, longDate, vnToday } from '~/shared/vn-time';

import { DayInput, DayStatus, StaffMonth } from '../../staff.type';

interface CalendarDay {
  date: string;
  number: number;
  status: DayStatus | undefined;
  isFuture: boolean;
  label: string;
}

// Lịch tháng của một nhân sự: bấm một ngày, rồi bấm Cả ngày, Nửa ngày hoặc Nghỉ
@Component({
  imports: [Icon, InitialPipe, QuantityPipe, RouterLink],
  selector: 'app-staff-staff-card',
  styleUrl: './staff-card.scss',
  templateUrl: './staff-card.html',
})
export class StaffCard {
  readonly person = input.required<StaffMonth>();
  // Một ngày bất kỳ trong tháng đang xem
  readonly month = input.required<string>();
  readonly canUpdate = input.required<boolean>();
  readonly isBusy = input.required<boolean>();
  readonly marked = output<DayInput>();

  protected readonly text = VI.staff;
  protected readonly statuses: readonly DayStatus[] = ['full', 'half', 'off'];
  protected readonly today = vnToday();
  private readonly period = computed(() => periodOf('month', this.month()));

  // Mở tháng này thì chọn sẵn hôm nay, tháng khác thì chọn ngày đầu
  protected readonly selected = linkedSignal(() => {
    const { from, to } = this.period();
    return from <= this.today && this.today <= to ? this.today : from;
  });
  protected readonly selectedLabel = computed(() => longDate(this.selected()));
  protected readonly selectedStatus = computed(() => this.statusOf(this.selected()));

  // Số ô trống trước ngày 1, tuần bắt đầu từ thứ Hai
  protected readonly blanks = computed(() => {
    const weekday = new Date(`${this.period().from}T00:00:00Z`).getUTCDay();
    return Array.from({ length: (weekday + 6) % 7 }, (_, index) => index);
  });
  protected readonly days = computed<CalendarDay[]>(() => {
    const { from, to } = this.period();
    return Array.from({ length: daysBetween(from, to) + 1 }, (_, index) => {
      const date = addDays(from, index);
      const status = this.statusOf(date);
      const state = status ? this.text.status[status] : this.text.unmarked;
      return {
        date,
        number: index + 1,
        status,
        isFuture: date > this.today,
        label: `Ngày ${index + 1}: ${state}`,
      };
    });
  });

  // Bấm lại đúng tình trạng đang có là bỏ chấm
  protected mark(status: DayStatus): void {
    this.marked.emit({
      date: this.selected(),
      status: this.selectedStatus() === status ? null : status,
    });
  }

  private statusOf(date: string): DayStatus | undefined {
    return this.person().days.find((day) => day.date === date)?.status;
  }
}
