import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { form, FormField, FormRoot, required } from '@angular/forms/signals';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { apiErrorMessage } from '~/shared/api-error';
import { FieldError } from '~/shared/field-error/field-error';
import { VI } from '~/shared/i18n/vi';
import { ScreenPermissions } from '~/shared/screen-code';
import { submission } from '~/shared/submission';

import { PermissionTable } from '../module/permission-table/permission-table';
import { UserPicker } from '../module/user-picker/user-picker';
import { PermissionGroupsService } from '../permission-groups.service';

@Component({
  imports: [FieldError, FormField, FormRoot, PermissionTable, RouterLink, UserPicker],
  selector: 'app-permission-groups-process',
  styleUrl: './process.scss',
  templateUrl: './process.html',
})
export class Process {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly groupsService = inject(PermissionGroupsService);

  // Lấy từ URL: có id là sửa, không có là thêm mới
  readonly id = input<string>();

  protected readonly text = VI.permissionGroups;
  protected readonly common = VI.common;
  protected readonly group = this.groupsService.getGroup(this.id);
  protected readonly screens = this.groupsService.getScreens();
  protected readonly users = this.groupsService.getUserOptions();

  private readonly savedGroup = computed(() =>
    this.group.hasValue() ? this.group.value() : undefined,
  );
  protected readonly isSystem = computed(() => this.savedGroup()?.isSystem ?? false);
  protected readonly canDelete = computed(
    () => !!this.id() && !this.isSystem() && this.auth.can('settings.permission-groups', 'delete'),
  );
  protected readonly isLoading = computed(
    () => this.group.isLoading() || this.screens.isLoading() || this.users.isLoading(),
  );
  protected readonly loadError = computed(() => {
    const error = this.group.error() ?? this.screens.error() ?? this.users.error();
    return error ? apiErrorMessage(error) : undefined;
  });

  protected readonly userIds = linkedSignal<string[]>(() => this.savedGroup()?.userIds ?? []);
  protected readonly permissions = linkedSignal<ScreenPermissions>(
    () => this.savedGroup()?.permissions ?? {},
  );
  protected readonly serverError = signal<string | undefined>(undefined);
  protected readonly groupForm = form(
    linkedSignal(() => ({ name: this.savedGroup()?.name ?? '' })),
    (path) => required(path.name, { message: VI.common.required }),
    submission(this.serverError, () => this.save()),
  );

  protected readonly isConfirmingDelete = signal(false);
  protected readonly deleteError = signal<string | undefined>(undefined);

  protected async deleteGroup(): Promise<void> {
    const id = this.id();
    if (!id) return;
    try {
      await this.groupsService.deleteGroup(id);
      await this.finish();
    } catch (error) {
      this.deleteError.set(apiErrorMessage(error));
    }
  }

  private async save(): Promise<void> {
    const id = this.id();
    const input = {
      name: this.groupForm().value().name,
      userIds: this.userIds(),
      permissions: this.permissions(),
    };
    if (id) await this.groupsService.updateGroup(id, input);
    else await this.groupsService.createGroup(input);
    await this.finish();
  }

  // Quyền của chính mình có thể vừa đổi, nên tải lại trước khi về danh sách
  private async finish(): Promise<void> {
    await this.auth.refresh();
    await this.router.navigateByUrl('/settings/permission-groups/get-list');
  }
}
