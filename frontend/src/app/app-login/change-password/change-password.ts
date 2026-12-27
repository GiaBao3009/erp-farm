import { Component, computed, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, minLength, required, validate } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { submission } from '~/shared/submission';

@Component({
  imports: [FieldError, FormField, FormRoot, Icon, RouterLink],
  selector: 'app-change-password',
  styleUrl: './change-password.scss',
  templateUrl: './change-password.html',
})
export class ChangePassword {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  protected readonly text = VI.changePassword;
  protected readonly common = VI.common;
  protected readonly isRequired = computed(() => this.auth.user()?.mustChangePassword ?? false);
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly passwordForm = form(
    signal({ current: '', next: '', confirm: '' }),
    (path) => {
      required(path.current, { message: VI.common.required });
      required(path.next, { message: VI.common.required });
      minLength(path.next, 8, { message: VI.common.passwordTooShort });
      validate(path.confirm, ({ value, valueOf }) =>
        value() === valueOf(path.next)
          ? undefined
          : { kind: 'mismatch', message: VI.common.passwordMismatch },
      );
    },
    submission(this.serverError, () => this.save()),
  );

  private async save(): Promise<void> {
    const { current, next } = this.passwordForm().value();
    // Bước 1: Đổi mật khẩu, các thiết bị khác bị đăng xuất
    await this.auth.changePassword(current, next);
    // Bước 2: Vào app
    await this.router.navigateByUrl('/');
  }
}
