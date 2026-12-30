import { Routes } from '@angular/router';

import { morePageGuard, screenGuard, settingsPageGuard } from '~/services/auth-guard';

export const settingsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'menu' },
  {
    // Không cần quyền: tài khoản của mình, đăng xuất. Ai xem được Tổng quan thì mở pop-up ở đó
    path: 'menu',
    canActivate: [settingsPageGuard],
    loadChildren: () => import('./menu/menu.routes').then((m) => m.menuRoutes),
  },
  {
    // Không cần quyền: chỉ hiện mục được xem
    path: 'more',
    canActivate: [morePageGuard],
    loadChildren: () => import('./more/more.routes').then((m) => m.moreRoutes),
  },
  {
    path: 'users',
    data: { screenCode: 'settings.users' },
    canActivate: [screenGuard],
    loadChildren: () => import('./users/users.routes').then((m) => m.usersRoutes),
  },
  {
    path: 'permission-groups',
    data: { screenCode: 'settings.permission-groups' },
    canActivate: [screenGuard],
    loadChildren: () =>
      import('./permission-groups/permission-groups.routes').then((m) => m.permissionGroupsRoutes),
  },
  {
    path: 'ai-models',
    data: { screenCode: 'settings.ai-models' },
    canActivate: [screenGuard],
    loadChildren: () => import('./ai-models/ai-models.routes').then((m) => m.aiModelsRoutes),
  },
];
