import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const overviewRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/overview') },
  {
    path: 'dashboard',
    data: { screenCode: 'overview.dashboard' },
    canActivate: [screenGuard],
    loadChildren: () => import('./dashboard/dashboard.routes').then((m) => m.dashboardRoutes),
  },
];
