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
];
