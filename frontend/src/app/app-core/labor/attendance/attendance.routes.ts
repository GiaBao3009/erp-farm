import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadProcess = () => import('./process/process').then((m) => m.Process);

export const attendanceRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Thêm người
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa việc của một người
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa, ẩn tên thợ
    path: 'workers',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./workers/workers').then((m) => m.Workers),
  },
];
