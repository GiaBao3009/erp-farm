import { VI } from '../i18n/vi';
import { IconName } from '../icon/icon';
import { ScreenCode } from '../screen-code';

export interface SettingsLink {
  icon: IconName;
  screenCode: ScreenCode;
  link: string;
  title: string;
}

// Các trang quản lý mở từ Cài đặt, nơi dùng tự lọc theo quyền
export const SETTINGS_LINKS: readonly SettingsLink[] = [
  {
    icon: 'people',
    screenCode: 'settings.users',
    link: '/settings/users',
    title: VI.users.title,
  },
  {
    icon: 'settings',
    screenCode: 'settings.permission-groups',
    link: '/settings/permission-groups',
    title: VI.permissionGroups.title,
  },
  {
    icon: 'ai',
    screenCode: 'settings.ai-models',
    link: '/settings/ai-models',
    title: VI.aiModels.title,
  },
];
