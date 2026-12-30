import { Component, computed, inject, input, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FinishQuestion, SuppliesUsed } from '~/shared/farm-work';
import { FinishBox } from '~/shared/finish-box/finish-box';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { StaffDays } from '~/shared/staff-days/staff-days';
import { longDate } from '~/shared/vn-time';

import { AttendanceService } from '../attendance.service';
import { AttendanceStore } from '../attendance.store';
import { DayItem } from '../attendance.type';
import { countText, jobViews } from '../attendance.view';
import { JobRow } from '../module/job-row/job-row';

// Trang Chấm công: người làm tháng ở trên, thợ khoán ở dưới. Trả tiền thì ở Chi phí, thẻ Tiền công
@Component({
  imports: [FinishBox, Icon, JobRow, RouterLink, StaffDays],
  providers: [AttendanceStore],
  selector: 'app-attendance-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly attendanceService = inject(AttendanceService);
  protected readonly store = inject(AttendanceStore);

  // ?only=late: bấm Việc trễ ở Tổng quan thì chỉ xem thợ quá hạn
  readonly only = input<string>();

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly canCreate = computed(() => this.auth.can('labor.attendance', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('labor.attendance', 'update'));
  protected readonly canSeeMoney = computed(() => this.auth.can('labor.work-orders', 'view'));
  protected readonly canSeeStaff = computed(() => this.auth.can('labor.staff', 'view'));
  // Một nút Thêm người, vào trong rồi chọn thợ khoán hay người làm tháng
  protected readonly addLink = computed(() => {
    if (this.canCreate()) return '/labor/attendance/process';
    return this.auth.can('labor.staff', 'create') ? '/labor/staff/process' : undefined;
  });

  protected readonly dateText = computed(() => longDate(this.store.today()));
  protected readonly jobs = computed(() => jobViews(this.store.items(), this.store.today()));
  protected readonly isOnlyLate = computed(() => this.only() === 'late');
  protected readonly shownJobs = computed(() =>
    this.isOnlyLate() ? this.jobs().filter(({ group }) => group === 'late') : this.jobs(),
  );
  protected readonly jobCounts = computed(() => countText(this.jobs()));
  protected readonly loadError = computed(() => {
    const error = this.store.day.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  private readonly openAmounts = this.attendanceService.getOpenAmounts(this.canSeeMoney);
  private readonly amounts = computed(
    () =>
      new Map(
        (this.openAmounts.hasValue() ? this.openAmounts.value() : []).map(({ id, amount }) => [
          id,
          amount,
        ]),
      ),
  );

  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);
  // Người đang hỏi phân thuốc đã dùng trước khi báo xong
  protected readonly finishing = signal<{ itemId: string; question: FinishQuestion } | undefined>(
    undefined,
  );

  // undefined là không được xem tiền hoặc chưa tải được
  protected amountOf(id: string): string | null | undefined {
    return this.amounts().get(id);
  }

  protected setDone(item: DayItem, isDone: boolean): Promise<void> {
    this.finishing.set(undefined);
    return this.run(async () => {
      // Người cuối của việc có phân thuốc thì phải nhập lượng đã dùng trước
      const question = isDone ? await this.attendanceService.askFinish(item.id) : undefined;
      if (question?.supplies) {
        this.finishing.set({ itemId: item.id, question });
        return;
      }
      await this.attendanceService.setDone(item.id, isDone);
      this.store.day.reload();
    });
  }

  protected undoStart(item: DayItem): Promise<void> {
    return this.run(async () => {
      await this.attendanceService.undoStart(item.id);
      this.store.day.reload();
    });
  }

  protected finish(id: string, used: SuppliesUsed): Promise<void> {
    return this.run(async () => {
      await this.attendanceService.setDone(id, true, used);
      this.finishing.set(undefined);
      this.store.day.reload();
    });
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
      // Bước 3: Lỗi thì giữ ô nhập đang mở để sửa
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}
