import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const weatherRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/weather') },
  {
    path: 'forecast',
    data: { screenCode: 'weather.forecast' },
    canActivate: [screenGuard],
    loadChildren: () => import('./forecast/forecast.routes').then((m) => m.forecastRoutes),
  },
];
