import { Component, computed, inject, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { shortDate, vnToday } from '~/shared/vn-time';

import { StaffCalendar } from './staff-calendar/staff-calendar';
import { StaffService } from './staff.service';
import { DayStatus, StaffMonth } from './staff.type';

type Panel = 'calendar' | 'menu' | 'leave';

// Người làm tháng: chấm hôm nay ngay trên dòng, bấm tên mở lịch tháng, nút … cho việc ít dùng.
// Dùng ở trang Chấm công và ở trang riêng của người chỉ có quyền Nhân sự
@Component({
  imports: [InitialPipe, QuantityPipe, RouterLink, StaffCalendar],
  selector: 'app-staff-days',
  templateUrl: './staff-days.html',
})
export class StaffDays {
  private readonly auth = inject(AuthService);
  private readonly staffService = inject(StaffService);

  // Đã cho ai nghỉ hẳn hoặc làm lại
  readonly changed = output<void>();

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly statuses: readonly DayStatus[] = ['full', 'half', 'off'];
  protected readonly today = vnToday();
  protected readonly canUpdate = computed(() => this.auth.can('labor.staff', 'update'));
  protected readonly canLeave = computed(() => this.auth.can('labor.staff', 'delete'));
  protected readonly canSetRate = computed(() => this.auth.can('labor.salaries', 'update'));
  protected readonly hasMenu = computed(
    () => this.canUpdate() || this.canLeave() || this.canSetRate(),
  );

  protected readonly staff = this.staffService.getMonth(() => this.today);
  private readonly people = computed(() => (this.staff.hasValue() ? this.staff.value() : []));
  protected readonly working = computed(() => this.people().filter(({ isActive }) => isActive));
  protected readonly gone = computed(() => this.people().filter(({ isActive }) => !isActive));
  protected readonly errorMessage = computed(() => {
    const error = this.staff.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  // Mỗi lúc chỉ mở một khối, của một người
  protected readonly open = signal<{ id: string; panel: Panel } | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected isOpen(id: string, panel: Panel): boolean {
    const open = this.open();
    return open?.id === id && open.panel === panel;
  }

  protected toggle(id: string, panel: Panel): void {
    this.open.set(this.isOpen(id, panel) ? undefined : { id, panel });
  }

  protected statusToday(person: StaffMonth): DayStatus | undefined {
    return person.days.find(({ date }) => date === this.today)?.status;
  }

  // Người hẹn vào làm ngày sau thì chưa chấm được
  protected canMark(person: StaffMonth): boolean {
    return this.canUpdate() && !person.isLocked && (person.startedOn ?? '') <= this.today;
  }

  // ", vào làm từ 16/12", chỉ nói khi vào làm trong tháng này
  protected startedText({ startedOn }: StaffMonth): string {
    const isThisMonth = startedOn && startedOn.slice(0, 7) >= this.today.slice(0, 7);
    return isThisMonth ? `, ${this.text.startedFrom} ${shortDate(startedOn)}` : '';
  }

  // Bấm lại đúng tình trạng đang có là bỏ chấm
  protected mark(person: StaffMonth, status: DayStatus): Promise<void> {
    const next = this.statusToday(person) === status ? null : status;
    return this.run(() => this.staffService.markDay(person.id, { date: this.today, status: next }));
  }

  protected setLeft(id: string, isLeft: boolean): Promise<void> {
    return this.run(async () => {
      await this.staffService.setLeft(id, isLeft);
      this.open.set(undefined);
      this.changed.emit();
    });
  }

  protected reload(): void {
    this.staff.reload();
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
      // Bước 3: Tải lại số ngày công
      this.isBusy.set(false);
      this.staff.reload();
    }
  }
}
