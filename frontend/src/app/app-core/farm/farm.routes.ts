import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const farmRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/farm') },
  {
    path: 'plots',
    data: { screenCode: 'farm.plots' },
    canActivate: [screenGuard],
    loadChildren: () => import('./plots/plots.routes').then((m) => m.plotsRoutes),
  },
  {
    path: 'farm-logs',
    data: { screenCode: 'farm.farm-logs' },
    canActivate: [screenGuard],
    loadChildren: () => import('./farm-logs/farm-logs.routes').then((m) => m.farmLogsRoutes),
  },
  {
    path: 'guides',
    data: { screenCode: 'farm.guides' },
    canActivate: [screenGuard],
    loadChildren: () => import('./guides/guides.routes').then((m) => m.guidesRoutes),
  },
];
