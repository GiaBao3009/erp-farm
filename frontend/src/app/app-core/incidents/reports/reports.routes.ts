import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const reportsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Báo sự cố
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
];
