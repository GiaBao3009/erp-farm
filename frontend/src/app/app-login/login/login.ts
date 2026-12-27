import { Component, inject, signal } from '@angular/core';
import { form, FormField, FormRoot, required } from '@angular/forms/signals';
import { Router } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { submission } from '~/shared/submission';

@Component({
  imports: [FieldError, FormField, FormRoot, Icon],
  selector: 'app-login',
  styleUrl: './login.scss',
  templateUrl: './login.html',
})
export class Login {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  protected readonly text = VI.login;
  protected readonly appName = VI.appName;
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly loginForm = form(
    signal({ phone: '', password: '' }),
    (path) => {
      required(path.phone, { message: VI.common.required });
      required(path.password, { message: VI.common.required });
    },
    submission(this.serverError, () => this.login()),
  );

  private async login(): Promise<void> {
    const { phone, password } = this.loginForm().value();
    // Bước 1: Đăng nhập. BE đặt cookie, JavaScript không đọc được
    await this.auth.login(phone, password);
    // Bước 2: Vào app. authGuard tự chuyển sang đổi mật khẩu nếu cần
    await this.router.navigateByUrl('/');
  }
}
