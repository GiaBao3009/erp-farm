import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';

import { Action, ScreenCode } from '~/shared/screen-code';

import { AuthService } from './auth.service';

const OVERVIEW = '/overview/dashboard/main';

// Chưa đăng nhập thì về trang đăng nhập, mật khẩu tạm thì phải đổi trước.
export const authGuard: CanActivateFn = async () => {
  const router = inject(Router);
  const user = await inject(AuthService).load();
  if (!user) return router.parseUrl('/login');
  return user.mustChangePassword ? router.parseUrl('/change-password') : true;
};

// Chỉ cần đăng nhập, dùng cho trang đổi mật khẩu.
export const loggedInGuard: CanActivateFn = async () => {
  const router = inject(Router);
  return (await inject(AuthService).load()) ? true : router.parseUrl('/login');
};

// Đọc screenCode và action (mặc định là view) khai báo trong data của route.
export const screenGuard: CanActivateFn = async (route) => {
  const auth = inject(AuthService);
  const router = inject(Router);
  await auth.load();
  const screen = route.data['screenCode'] as ScreenCode;
  const action = (route.data['action'] as Action | undefined) ?? 'view';
  return auth.can(screen, action) ? true : router.parseUrl(fallback(auth));
};

// Cài đặt là pop-up ở Tổng quan. Ai không xem được Tổng quan mới mở thành trang.
export const settingsPageGuard: CanActivateFn = async () => {
  const auth = inject(AuthService);
  const router = inject(Router);
  await auth.load();
  return auth.can('overview.dashboard', 'view')
    ? router.createUrlTree([OVERVIEW], { queryParams: { panel: 'settings' } })
    : true;
};

// Trang Thêm chỉ dành cho người không xem được Tổng quan.
export const morePageGuard: CanActivateFn = async () => {
  const auth = inject(AuthService);
  const router = inject(Router);
  await auth.load();
  return auth.can('overview.dashboard', 'view') ? router.parseUrl(OVERVIEW) : true;
};

// Nơi về khi mở trang không có quyền
function fallback(auth: AuthService): string {
  return auth.can('overview.dashboard', 'view') ? OVERVIEW : '/settings/menu/main';
}
