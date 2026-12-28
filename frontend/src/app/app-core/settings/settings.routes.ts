import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const settingsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'menu' },
  {
    // Ai đăng nhập cũng vào được: tài khoản của mình, đăng xuất
    path: 'menu',
    loadChildren: () => import('./menu/menu.routes').then((m) => m.menuRoutes),
  },
  {
    // Ai đăng nhập cũng vào được: chỉ hiện mục được xem
    path: 'more',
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
