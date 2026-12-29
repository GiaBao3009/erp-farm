import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const financeRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/finance') },
  {
    path: 'expenses',
    data: { screenCode: 'finance.expenses' },
    canActivate: [screenGuard],
    loadChildren: () => import('./expenses/expenses.routes').then((m) => m.expensesRoutes),
  },
  {
    path: 'labor-costs',
    data: { screenCode: 'finance.labor-costs' },
    canActivate: [screenGuard],
    loadChildren: () => import('./labor-costs/labor-costs.routes').then((m) => m.laborCostsRoutes),
  },
  {
    path: 'supply-costs',
    data: { screenCode: 'finance.supply-costs' },
    canActivate: [screenGuard],
    loadChildren: () =>
      import('./supply-costs/supply-costs.routes').then((m) => m.supplyCostsRoutes),
  },
];
