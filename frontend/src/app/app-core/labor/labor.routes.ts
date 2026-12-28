import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const laborRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/labor') },
  {
    path: 'attendance',
    data: { screenCode: 'labor.attendance' },
    canActivate: [screenGuard],
    loadChildren: () => import('./attendance/attendance.routes').then((m) => m.attendanceRoutes),
  },
  {
    path: 'work-orders',
    data: { screenCode: 'labor.work-orders' },
    canActivate: [screenGuard],
    loadChildren: () => import('./work-orders/work-orders.routes').then((m) => m.workOrdersRoutes),
  },
  {
    path: 'staff',
    data: { screenCode: 'labor.staff' },
    canActivate: [screenGuard],
    loadChildren: () => import('./staff/staff.routes').then((m) => m.staffRoutes),
  },
  {
    path: 'salaries',
    data: { screenCode: 'labor.salaries' },
    canActivate: [screenGuard],
    loadChildren: () => import('./salaries/salaries.routes').then((m) => m.salariesRoutes),
  },
];
