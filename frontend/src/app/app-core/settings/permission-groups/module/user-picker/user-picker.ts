import { Component, input, model } from '@angular/core';

import { VI } from '~/shared/i18n/vi';

import { UserOption } from '../../permission-groups.type';

@Component({
  selector: 'app-permission-groups-user-picker',
  styleUrl: './user-picker.scss',
  templateUrl: './user-picker.html',
})
export class UserPicker {
  readonly users = input.required<UserOption[]>();
  readonly selectedIds = model.required<string[]>();

  protected readonly text = VI.permissionGroups;
  protected readonly lockedText = VI.users.locked;

  protected toggleUser(id: string, isSelected: boolean): void {
    this.selectedIds.update((ids) =>
      isSelected ? [...ids, id] : ids.filter((selectedId) => selectedId !== id),
    );
  }
}
