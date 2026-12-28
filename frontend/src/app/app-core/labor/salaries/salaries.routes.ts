import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const salariesRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Đặt mức lương của một người
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
];
