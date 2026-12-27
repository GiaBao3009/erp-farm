import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadProcess = () => import('./process/process').then((m) => m.Process);
const loadHill = () => import('./hill/hill').then((m) => m.HillProcess);

export const plotsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Thêm lô
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa lô
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Thêm đồi
    path: 'hill',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadHill,
  },
  {
    // Sửa đồi
    path: 'hill/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadHill,
  },
];
