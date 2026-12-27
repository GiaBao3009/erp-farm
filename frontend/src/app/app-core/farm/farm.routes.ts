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
];
