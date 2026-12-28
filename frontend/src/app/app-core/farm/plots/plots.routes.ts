import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadProcess = () => import('./process/process').then((m) => m.Process);

export const plotsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Sổ cây của một đồi: cây chết, trồng dặm
    path: 'trees/:plotId',
    loadComponent: () => import('./trees/trees').then((m) => m.Trees),
  },
  {
    // Thêm đồi
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa đồi
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
];
