import { Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';

import { AttendanceService } from '../attendance.service';
import { Worker } from '../attendance.type';

// Sửa tên gõ sai, ẩn người không làm nữa
@Component({
  imports: [EmptyState, InitialPipe, RouterLink],
  selector: 'app-attendance-workers',
  styleUrl: './workers.scss',
  templateUrl: './workers.html',
})
export class Workers {
  private readonly attendanceService = inject(AttendanceService);

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly workers = this.attendanceService.getWorkers();
  protected readonly loadError = computed(() => {
    const error = this.workers.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly editing = signal<{ id: string; name: string } | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected async save(worker: Worker): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Lưu, đóng ô sửa và tải lại
      await this.attendanceService.updateWorker(worker);
      this.editing.set(undefined);
      this.workers.reload();
    } catch (error) {
      // Bước 3: Lỗi thì giữ ô sửa để nhập lại
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}
