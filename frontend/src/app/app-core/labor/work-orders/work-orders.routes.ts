import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const workOrdersRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Điền tiền cho việc của một người. Thêm người thì ở module attendance
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
];
