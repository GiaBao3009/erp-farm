import { Component, input, output, signal } from '@angular/core';
import { form, FormField, FormRoot, minLength, required } from '@angular/forms/signals';

import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';

@Component({
  imports: [FieldError, FormField, FormRoot],
  selector: 'app-users-reset-password',
  styleUrl: './reset-password.scss',
  templateUrl: './reset-password.html',
})
export class ResetPassword {
  readonly message = input<string>();
  readonly resetPassword = output<string>();

  protected readonly text = VI.users;
  protected readonly resetForm = form(
    signal({ password: '' }),
    (path) => {
      required(path.password, { message: VI.common.required });
      minLength(path.password, 8, { message: VI.common.passwordTooShort });
    },
    {
      submission: {
        action: async () => {
          this.resetPassword.emit(this.resetForm().value().password);
          return undefined;
        },
      },
    },
  );
}
