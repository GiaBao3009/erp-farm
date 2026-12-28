import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

import { StaffService } from '../staff.service';

// Thêm nhân sự, sửa tên và công việc
@Component({
  imports: [FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-staff-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly router = inject(Router);
  private readonly staffService = inject(StaffService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly staff = this.staffService.getMonth(() => vnToday());
  private readonly saved = computed(() =>
    this.staff.hasValue()
      ? this.staff.value().find((person) => person.id === this.id())
      : undefined,
  );
  protected readonly loadError = computed(() => {
    const error = this.staff.error();
    if (error) return apiErrorMessage(error);
    return this.id() && !this.staff.isLoading() && !this.saved() ? VI.common.notFound : undefined;
  });

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly staffForm = form(
    linkedSignal(() => ({
      name: this.saved()?.name ?? '',
      position: this.saved()?.position ?? '',
      isActive: this.saved()?.isActive ?? true,
    })),
    (path) => {
      required(path.name, { message: VI.common.required });
      required(path.position, { message: VI.common.required });
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    // Bước 1: Lưu
    await this.staffService.save(this.id(), this.staffForm().value());
    // Bước 2: Về danh sách
    await this.router.navigateByUrl('/labor/staff/get-list');
  }
}
