import { Action, ScreenCode, ScreenPermissions } from '~/shared/screen-code';

export interface PermissionGroupSummary {
  id: string;
  name: string;
  isSystem: boolean;
  userCount: number;
}

export interface PermissionGroup {
  id: string;
  name: string;
  isSystem: boolean;
  userIds: string[];
  permissions: ScreenPermissions;
}

export interface PermissionGroupInput {
  name: string;
  userIds: string[];
  permissions: ScreenPermissions;
}

// Màn hình có thể cấp quyền, kèm các quyền có nghĩa với màn hình đó
export interface PermissionScreen {
  code: ScreenCode;
  actions: Action[];
}

// Người có thể chọn vào nhóm
export interface UserOption {
  id: string;
  phone: string;
  fullName: string;
  isActive: boolean;
}
