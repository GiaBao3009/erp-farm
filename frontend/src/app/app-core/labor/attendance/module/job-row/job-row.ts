import { Component, computed, input, output, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { supplyPhotoUrl } from '~/shared/farm-work';
import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { InitialPipe } from '~/shared/initial-pipe';
import { Photo } from '~/shared/photo/photo';
import { QuantityPipe } from '~/shared/quantity-pipe';
import { VndPipe } from '~/shared/vnd-pipe';

import { taskPhotoUrl } from '../../attendance.service';
import { JobView } from '../../attendance.view';

// Một thợ khoán: việc gì, ở đâu, hạn tới đâu, một nút cho bước tiếp theo
@Component({
  imports: [HillPipe, InitialPipe, Photo, QuantityPipe, RouterLink, VndPipe],
  selector: 'app-attendance-job-row',
  styleUrl: './job-row.scss',
  templateUrl: './job-row.html',
})
export class JobRow {
  readonly view = input.required<JobView>();
  // undefined là không được xem tiền, null là chưa có giá
  readonly amount = input.required<string | null | undefined>();
  readonly canCreate = input.required<boolean>();
  readonly canUpdate = input.required<boolean>();
  readonly isBusy = input.required<boolean>();

  readonly started = output<void>();
  readonly startUndone = output<void>();
  readonly doneChanged = output<boolean>();

  protected readonly text = VI.attendance;
  protected readonly common = VI.common;
  protected readonly item = computed(() => this.view().item);
  protected readonly isOpenJob = computed(() => this.item().status === 'in_progress');
  protected readonly isEditable = computed(() => this.canUpdate() && this.item().status !== 'paid');
  protected readonly supplyPhotoUrl = supplyPhotoUrl;
  protected readonly photoUrl = computed(() => taskPhotoUrl(this.item().photoId, true));
  protected readonly largePhotoUrl = computed(() => taskPhotoUrl(this.item().photoId, false));
  protected readonly isPhotoOpen = signal(false);
  protected readonly isMenuOpen = signal(false);

  protected undoStart(): void {
    this.isMenuOpen.set(false);
    this.startUndone.emit();
  }

  protected reopen(): void {
    this.isMenuOpen.set(false);
    this.doneChanged.emit(false);
  }
}
