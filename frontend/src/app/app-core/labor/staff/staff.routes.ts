import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadProcess = () => import('./process/process').then((m) => m.Process);

export const staffRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Thêm nhân sự
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa tên, công việc
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
];
