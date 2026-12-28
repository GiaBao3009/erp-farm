import { DatePipe } from '@angular/common';
import { Component, computed, inject, linkedSignal, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { EmptyState } from '~/shared/empty-state/empty-state';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { Photo } from '~/shared/photo/photo';
import { jpegUrl } from '~/shared/shrink-photo';
import { VN_TIMEZONE } from '~/shared/vn-time';

import { incidentPhotoUrl, ReportsService } from '../reports.service';

// Việc đang làm với một dòng: ghi đã xử lý, hoặc hỏi lại trước khi xóa
interface OpenAction {
  id: string;
  kind: 'resolve' | 'delete';
}

// Sự cố trong vườn: chưa xử lý và đã xử lý
@Component({
  imports: [DatePipe, EmptyState, Icon, Photo, RouterLink],
  selector: 'app-reports-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);
  private readonly reportsService = inject(ReportsService);

  protected readonly text = VI.incidents;
  protected readonly common = VI.common;
  protected readonly timezone = VN_TIMEZONE;
  protected readonly photoUrl = incidentPhotoUrl;
  protected readonly canCreate = computed(() => this.auth.can('incidents.reports', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('incidents.reports', 'update'));
  protected readonly canDelete = computed(() => this.auth.can('incidents.reports', 'delete'));

  // Mở ra là xem các sự cố chưa xử lý. Đổi thẻ thì về trang 1
  protected readonly isResolved = signal(false);
  protected readonly page = linkedSignal({ source: this.isResolved, computation: () => 1 });
  protected readonly incidents = this.reportsService.getIncidents(this.isResolved, this.page);
  protected readonly items = computed(() =>
    this.incidents.hasValue()
      ? this.incidents.value().items.map((item) => ({
          ...item,
          thumbnailUrl: item.thumbnail && jpegUrl(item.thumbnail),
        }))
      : [],
  );
  protected readonly hasMore = computed(
    () => this.incidents.hasValue() && this.incidents.value().hasMore,
  );
  protected readonly errorMessage = computed(() => {
    const error = this.incidents.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly openPhotoId = signal<string | undefined>(undefined);
  protected readonly openAction = signal<OpenAction | undefined>(undefined);
  protected readonly isBusy = signal(false);
  protected readonly actionError = signal<string | undefined>(undefined);

  protected isOpen(id: string, kind: OpenAction['kind']): boolean {
    const action = this.openAction();
    return action?.id === id && action.kind === kind;
  }

  protected togglePhoto(id: string): void {
    this.openPhotoId.update((openId) => (openId === id ? undefined : id));
  }

  protected resolve(id: string, note: string): Promise<void> {
    return this.run(() => this.reportsService.resolve(id, { isResolved: true, note }));
  }

  protected reopen(id: string): Promise<void> {
    return this.run(() => this.reportsService.resolve(id, { isResolved: false, note: '' }));
  }

  protected remove(id: string): Promise<void> {
    return this.run(() => this.reportsService.remove(id));
  }

  private async run(action: () => Promise<void>): Promise<void> {
    // Bước 1: Chặn bấm nhiều lần
    if (this.isBusy()) return;
    this.isBusy.set(true);
    this.actionError.set(undefined);
    try {
      // Bước 2: Gửi, xong thì đóng ô đang mở và tải lại danh sách
      await action();
      this.openAction.set(undefined);
      this.incidents.reload();
    } catch (error) {
      // Lỗi thì giữ nguyên chữ đang gõ
      this.actionError.set(apiErrorMessage(error));
    } finally {
      this.isBusy.set(false);
    }
  }
}
