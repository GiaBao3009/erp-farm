import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, minLength, pattern, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { submission } from '~/shared/submission';

import { ResetPassword } from '../module/reset-password/reset-password';
import { UsersService } from '../users.service';

const PHONE_PATTERN = /^\s*(\+84|0)([\s.-]*\d){9}\s*$/;

@Component({
  imports: [FieldError, FormField, FormRoot, ResetPassword, RouterLink],
  selector: 'app-users-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly usersService = inject(UsersService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.users;
  protected readonly common = VI.common;
  protected readonly user = this.usersService.getUser(this.id);
  protected readonly isSelf = computed(() => this.id() === this.auth.user()?.id);
  protected readonly loadError = computed(() => {
    const error = this.user.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly resetMessage = signal<string | undefined>(undefined);

  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly userForm = form(
    linkedSignal(() => {
      const user = this.user.hasValue() ? this.user.value() : undefined;
      return {
        fullName: user?.fullName ?? '',
        phone: user?.phone ?? '',
        password: '',
        isActive: user?.isActive ?? true,
      };
    }),
    (path) => {
      required(path.fullName, { message: VI.common.required });
      required(path.phone, { message: VI.common.required });
      pattern(path.phone, PHONE_PATTERN, { message: VI.common.phoneInvalid });
      // Mật khẩu tạm chỉ nhập khi thêm mới
      required(path.password, { message: VI.common.required, when: () => !this.id() });
      minLength(path.password, 8, { message: VI.common.passwordTooShort });
    },
    submission(this.serverError, () => this.save()),
  );

  protected async resetPassword(password: string): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.usersService.resetPassword(id, password);
      this.resetMessage.set(this.text.resetDone);
    } catch (error) {
      this.resetMessage.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const { fullName, phone, password, isActive } = this.userForm().value();
    const id = this.id();
    // Bước 1: Lưu
    if (id) await this.usersService.updateUser(id, { fullName, phone, isActive });
    else await this.usersService.createUser({ fullName, phone, password });
    // Bước 2: Sửa chính mình thì cập nhật tên đang hiện, rồi về danh sách
    if (this.isSelf()) await this.auth.refresh();
    await this.router.navigateByUrl('/settings/users/get-list');
  }
}
