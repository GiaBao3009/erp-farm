import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { createRequestId } from '~/shared/request-id';
import { addDays, longDate } from '~/shared/vn-time';

import { AttendanceService } from '../attendance.service';
import { AttendanceStore, dayState, openEntry } from '../attendance.store';
import { AttendanceEntry, DayItem, DayState, TimeInput } from '../attendance.type';
import { DayRow } from '../module/day-row/day-row';
import { DayStats } from '../module/day-stats/day-stats';
import { TimeForm } from '../module/time-form/time-form';

const STATES: readonly DayState[] = ['waiting', 'working', 'left', 'done'];

type View = 'board' | 'list';
const VIEW_KEY = 'attendance-view';

// Ô nhập giờ đang mở. entry trống là ghi bù, dùng newId để gửi lại không bị trùng
interface OpenTime {
  itemId: string;
  newId: string;
  entry: AttendanceEntry | undefined;
}

@Component({
  imports: [DayRow, DayStats, EmptyState, Icon, RouterLink, TimeForm],
  providers: [AttendanceStore],
  selector: 'app-attendance-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly attendanceService = inject(AttendanceService);
  protected readonly store = inject(AttendanceStore);

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('labor.attendance', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('labor.attendance', 'update'));
  protected readonly canDelete = computed(() => this.auth.can('labor.attendance', 'delete'));
  protected readonly canSeeMoney = computed(() => this.auth.can('labor.work-orders', 'view'));

  protected readonly isPast = computed(() => this.store.date() < this.store.today());
  protected readonly dateText = computed(() => longDate(this.store.date()));

  protected readonly views: readonly View[] = ['board', 'list'];
  protected readonly view = signal<View>(savedView());
  // Người trễ hạn lên đầu
  private readonly sortedItems = computed(() =>
    [...this.store.items()].sort((a, b) => Number(b.isLate) - Number(a.isLate)),
  );
  // Bảng: mỗi tình trạng một cột. Danh sách: một nhóm, bấm vào làm không làm dòng đổi chỗ
  protected readonly groups = computed(() => {
    const items = this.sortedItems();
    if (this.view() === 'list') return [{ state: undefined, items }];
    return STATES.map((state) => ({
      state,
      items: items.filter((item) => dayState(item) === state),
    }));
  });
  protected readonly workingItems = computed(() =>
    this.store.items().filter((item) => openEntry(item) !== undefined),
  );
  protected readonly loadError = computed(() => {
    const error = this.store.day.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly canCheckOutAll = computed(
    () => this.store.isToday() && this.canUpdate() && this.workingItems().length > 1,
  );
  protected readonly isConfirmingAll = signal(false);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);
  protected readonly openTime = signal<OpenTime | undefined>(undefined);

  protected setView(view: View): void {
    this.view.set(view);
    localStorage.setItem(VIEW_KEY, view);
  }

  protected moveDate(days: number): void {
    this.goToDate(addDays(this.store.date(), days));
  }

  protected goToDate(date: string): void {
    if (!date) return;
    this.openTime.set(undefined);
    this.isConfirmingAll.set(false);
    this.store.date.set(date);
  }

  protected checkOutAll(): void {
    this.isConfirmingAll.set(false);
    this.store.checkOut(this.workingItems());
  }

  protected openTimeForm(item: DayItem, entry: AttendanceEntry | undefined): void {
    this.actionError.set(undefined);
    this.openTime.set({ itemId: item.id, newId: createRequestId(), entry });
  }

  protected saveTime(open: OpenTime, time: TimeInput): Promise<void> {
    return this.run(() =>
      open.entry
        ? this.attendanceService.updateEntry(open.entry.id, time)
        : this.attendanceService.addEntry(open.newId, open.itemId, time),
    );
  }

  protected deleteTime(entry: AttendanceEntry | undefined): Promise<void> {
    return this.run(async () => {
      if (entry) await this.attendanceService.deleteEntry(entry.id);
    });
  }

  protected setDone(item: DayItem, isDone: boolean): Promise<void> {
    this.openTime.set(undefined);
    return this.run(() => this.attendanceService.setDone(item.id, isDone));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu, xong thì đóng ô nhập giờ và tải lại danh sách
      await action();
      this.openTime.set(undefined);
      this.store.day.reload();
    } catch (error) {
      // Bước 3: Lỗi thì giữ ô nhập giờ đang mở để sửa
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}

// Lần đầu mở: màn hình rộng thì xem bảng, điện thoại thì xem danh sách
function savedView(): View {
  const saved = localStorage.getItem(VIEW_KEY);
  if (saved === 'board' || saved === 'list') return saved;
  return window.matchMedia('(min-width: 48rem)').matches ? 'board' : 'list';
}
