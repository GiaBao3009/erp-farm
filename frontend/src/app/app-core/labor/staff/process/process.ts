import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, hidden, pattern, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { AddPersonKind } from '~/shared/add-person/add-person-kind';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { MONEY_PATTERN, parseMoney } from '~/shared/number-input';
import { PayMethod } from '~/shared/salaries/salaries.type';
import { StaffService } from '~/shared/staff-days/staff.service';
import { submission } from '~/shared/submission';
import { vnToday } from '~/shared/vn-time';

// Thêm người làm tháng, sửa tên, công việc và ngày vào làm
@Component({
  imports: [AddPersonKind, FieldError, FormField, FormRoot, RouterLink],
  selector: 'app-staff-process',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly staffService = inject(StaffService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.staff;
  protected readonly common = VI.common;
  protected readonly salaryText = VI.salaries;
  protected readonly methods: readonly PayMethod[] = ['monthly', 'daily'];
  // Về trang Chấm công. Người chỉ có quyền Nhân sự thì về trang riêng
  protected readonly listUrl = this.auth.can('labor.attendance', 'view')
    ? '/labor/attendance/get-list'
    : '/labor/staff/get-list';
  // Chỉ người đặt được mức lương mới thấy ô lương
  protected readonly canSetRate = computed(
    () => !this.id() && this.auth.can('labor.salaries', 'update'),
  );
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
      startedOn: this.id() ? (this.saved()?.startedOn ?? '') : vnToday(),
      payMethod: 'monthly' as PayMethod,
      payRate: '',
    })),
    (path) => {
      required(path.name, { message: VI.common.required });
      required(path.position, { message: VI.common.required });
      hidden(path.payRate, { when: () => !this.canSetRate() });
      pattern(path.payRate, MONEY_PATTERN, { message: VI.common.moneyInvalid });
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    // Bước 1: Lưu
    const { startedOn, payMethod, payRate, ...value } = this.staffForm().value();
    const hasRate = this.canSetRate() && payRate.trim() !== '';
    await this.staffService.save(this.id(), {
      ...value,
      startedOn: startedOn || null,
      rate: hasRate ? { payMethod, payRate: parseMoney(payRate) } : undefined,
    });
    // Bước 2: Về danh sách
    await this.router.navigateByUrl(this.listUrl);
  }
}
