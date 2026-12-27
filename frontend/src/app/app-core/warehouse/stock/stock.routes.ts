import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadSupply = () => import('./supply/supply').then((m) => m.SupplyProcess);

export const stockRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  { path: 'history', loadComponent: () => import('./history/history').then((m) => m.History) },
  {
    // Thêm vật tư
    path: 'supply',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadSupply,
  },
  {
    // Sửa vật tư
    path: 'supply/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadSupply,
  },
  {
    path: 'receive',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./receive/receive').then((m) => m.Receive),
  },
  {
    path: 'issue',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: () => import('./issue/issue').then((m) => m.Issue),
  },
];
