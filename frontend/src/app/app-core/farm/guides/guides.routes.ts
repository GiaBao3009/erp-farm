import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

const loadProcess = () => import('./process/process').then((m) => m.Process);

export const guidesRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  {
    // Chọn giai đoạn cho một đồi
    path: 'stage/:hillId',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: () => import('./stage/stage').then((m) => m.Stage),
  },
  {
    // Thêm việc vào một giai đoạn: ?stageId=...
    path: 'process',
    data: { action: 'create' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
  {
    // Sửa việc
    path: 'process/:id',
    data: { action: 'update' },
    canActivate: [screenGuard],
    loadComponent: loadProcess,
  },
];
