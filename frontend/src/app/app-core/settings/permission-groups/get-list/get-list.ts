import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';

import { PermissionGroupsService } from '../permission-groups.service';

@Component({
  imports: [Icon, InitialPipe, RouterLink],
  selector: 'app-permission-groups-get-list',
  styleUrl: './get-list.scss',
  templateUrl: './get-list.html',
})
export class GetList {
  private readonly auth = inject(AuthService);

  protected readonly backText = VI.settings.back;
  protected readonly text = VI.permissionGroups;
  protected readonly common = VI.common;
  protected readonly groups = inject(PermissionGroupsService).getGroups();
  protected readonly canCreate = computed(() =>
    this.auth.can('settings.permission-groups', 'create'),
  );
  protected readonly canUpdate = computed(() =>
    this.auth.can('settings.permission-groups', 'update'),
  );
  protected readonly errorMessage = computed(() => {
    const error = this.groups.error();
    return error ? apiErrorMessage(error) : undefined;
  });
}
