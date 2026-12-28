import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const incidentsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'reports' },
  {
    path: 'reports',
    data: { screenCode: 'incidents.reports' },
    canActivate: [screenGuard],
    loadChildren: () => import('./reports/reports.routes').then((m) => m.reportsRoutes),
  },
];
