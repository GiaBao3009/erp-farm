import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const payablesRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
  {
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
  {
    // Trả một lần cho khoản này
    path: 'pay/:id',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./pay/pay').then((m) => m.Pay),
  },
];
