import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';

import { UsersService } from '../users.service';

@Component({
  imports: [Icon, InitialPipe, RouterLink],
  selector: 'app-users-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  protected readonly backText = VI.settings.back;
  protected readonly text = VI.users;
  protected readonly common = VI.common;
  protected readonly users = inject(UsersService).getUsers();
  protected readonly canCreate = computed(() => this.auth.can('settings.users', 'create'));
  protected readonly canUpdate = computed(() => this.auth.can('settings.users', 'update'));
  protected readonly errorMessage = computed(() => {
    const error = this.users.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
