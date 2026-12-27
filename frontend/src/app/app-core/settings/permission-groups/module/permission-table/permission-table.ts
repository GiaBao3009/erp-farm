import { Component, input, model } from '@angular/core';

import { VI } from '~/shared/i18n/vi';
import { Action, ActionSet, ScreenCode, ScreenPermissions } from '~/shared/screen-code';

import { PermissionScreen } from '../../permission-groups.type';

const NO_RIGHTS: ActionSet = { view: false, create: false, update: false, delete: false };

@Component({
  selector: 'app-permission-groups-permission-table',
  styleUrl: './permission-table.scss',
  templateUrl: './permission-table.html',
})
export class PermissionTable {
  readonly screens = input.required<PermissionScreen[]>();
  readonly disabled = input(false);
  readonly permissions = model.required<ScreenPermissions>();

  protected readonly text = VI.permissionGroups;
  protected readonly actionNames = VI.actions;
  protected readonly screenNames = VI.screens;
  protected readonly actions: readonly Action[] = ['view', 'create', 'update', 'delete'];

  protected isAllowed(code: ScreenCode, action: Action): boolean {
    return this.permissions()[code]?.[action] ?? false;
  }

  // Bỏ Xem thì mất cả Thêm, Sửa, Xóa. Tick Thêm, Sửa hoặc Xóa thì tự có Xem.
  protected toggleRight(code: ScreenCode, action: Action, isAllowed: boolean): void {
    this.permissions.update((permissions) => {
      const current = permissions[code] ?? NO_RIGHTS;
      const changed =
        action === 'view' && !isAllowed
          ? NO_RIGHTS
          : {
              ...current,
              [action]: isAllowed,
              view: action === 'view' ? isAllowed : current.view || isAllowed,
            };
      return { ...permissions, [code]: changed };
    });
  }
}
