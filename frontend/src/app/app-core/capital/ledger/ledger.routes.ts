import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const ledgerRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
  {
    // Nạp sổ Excel
    path: 'import',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./import/import').then((m) => m.ImportBook),
  },
  {
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./process/process').then((m) => m.Process),
  },
];
