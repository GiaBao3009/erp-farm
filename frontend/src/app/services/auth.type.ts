import { ScreenPermissions } from '~/shared/screen-code';

export interface Me {
  id: string;
  phone: string;
  fullName: string;
  mustChangePassword: boolean;
  permissions: ScreenPermissions;
}
