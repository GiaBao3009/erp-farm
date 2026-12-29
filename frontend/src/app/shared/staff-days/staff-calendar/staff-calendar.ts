import { Component, computed, inject, input, linkedSignal, output, signal } from '@angular/core';

import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { periodOf, PeriodUnit } from '~/shared/period';
import { PeriodPicker } from '~/shared/period-picker/period-picker';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { addDays, daysBetween, longDate, vnToday } from '~/shared/vn-time';

import { DayWorks } from '../day-works/day-works';
import { StaffService } from '../staff.service';
import { DayStatus, WorkInput } from '../staff.type';

interface CalendarDay {
  date: string;
  number: number;
  status: DayStatus | undefined;
  // Ngày chưa tới, trước khi vào làm hoặc sau khi nghỉ hẳn thì không chấm được
  isClosed: boolean;
  label: string;
}

// Lịch tháng: bấm một ngày, rồi bấm Cả ngày, Nửa ngày hoặc Nghỉ
@Component({
  imports: [DayWorks, PeriodPicker, QuantityPipe],
  selector: 'app-staff-days-calendar',
  styleUrl: './staff-calendar.scss',
  templateUrl: './staff-calendar.html',
})
export class StaffCalendar {
  private readonly staffService = inject(StaffService);

  readonly staffId = input.required<string>();
  readonly canUpdate = input.required<boolean>();
  // Đã chấm, trang ngoài tải lại số ngày công
  readonly changed = output<void>();

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly statuses: readonly DayStatus[] = ['full', 'half', 'off'];
  protected readonly today = vnToday();

  protected readonly units: readonly PeriodUnit[] = ['month'];
  protected readonly unit = signal<PeriodUnit>('month');
  protected readonly month = signal(this.today);
  private readonly period = computed(() => periodOf('month', this.month()));
  protected readonly staff = this.staffService.getMonth(this.month);
  protected readonly person = computed(() =>
    this.staff.hasValue() ? this.staff.value().find(({ id }) => id === this.staffId()) : undefined,
  );
  // Đồi để chọn khi ghi trong ngày ở đâu
  protected readonly plots = this.staffService.getPlots();
  protected readonly plotOptions = computed(() =>
    this.plots.hasValue() ? this.plots.value() : [],
  );
  protected readonly isBusy = signal(false);
  private readonly actionError = signal<string | undefined>(undefined);
  protected readonly errorMessage = computed(() => {
    const error = this.staff.error();
    return error ? apiErrorMessage(error) : this.actionError();
  });

  // Mở tháng này thì chọn sẵn hôm nay, tháng khác thì chọn ngày đầu
  protected readonly selected = linkedSignal(() => {
    const { from, to } = this.period();
    return from <= this.today && this.today <= to ? this.today : from;
  });
  protected readonly selectedLabel = computed(() => longDate(this.selected()));
  protected readonly selectedStatus = computed(() => this.statusOf(this.selected()));

  // Có đi làm thì mới ghi ở đồi nào, làm gì
  protected readonly workedDay = computed(() => {
    const day = this.person()?.days.find(({ date }) => date === this.selected());
    return day && day.status !== 'off' ? day : undefined;
  });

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
        isClosed: this.isClosed(date),
        label: `Ngày ${index + 1}: ${state}`,
      };
    });
  });

  // Bấm lại đúng tình trạng đang có là bỏ chấm
  protected mark(status: DayStatus): Promise<void> {
    const next = this.selectedStatus() === status ? null : status;
    const input = { date: this.selected(), status: next };
    return this.run(() => this.staffService.markDay(this.staffId(), input));
  }

  protected addWork(input: WorkInput): Promise<void> {
    return this.run(() => this.staffService.addWork(this.staffId(), input));
  }

  protected removeWork(workId: string): Promise<void> {
    return this.run(() => this.staffService.removeWork(this.staffId(), workId));
  }

  protected isClosed(date: string): boolean {
    const { startedOn, endedOn } = this.person() ?? {};
    return date > (endedOn ?? this.today) || date > this.today || date < (startedOn ?? '');
  }

  private statusOf(date: string): DayStatus | undefined {
    return this.person()?.days.find((day) => day.date === date)?.status;
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu
      await action();
    } catch (error) {
      this.actionError.set(apiErrorMessage(error));
    } finally {
      // Bước 3: Tải lại lịch và số ngày công
      this.isBusy.set(false);
      this.staff.reload();
      this.changed.emit();
    }
  }
}
