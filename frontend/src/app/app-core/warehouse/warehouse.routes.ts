import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const warehouseRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/warehouse') },
  {
    path: 'stock',
    data: { screenCode: 'warehouse.stock' },
    canActivate: [screenGuard],
    loadChildren: () => import('./stock/stock.routes').then((m) => m.stockRoutes),
  },
];
