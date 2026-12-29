import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const capitalRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/capital') },
  {
    // Cùng số liệu với Sổ ghi nên dùng chung quyền
    path: 'overview',
    data: { screenCode: 'capital.ledger' },
    canActivate: [screenGuard],
    loadChildren: () => import('./overview/overview.routes').then((m) => m.overviewRoutes),
  },
  {
    path: 'ledger',
    data: { screenCode: 'capital.ledger' },
    canActivate: [screenGuard],
    loadChildren: () => import('./ledger/ledger.routes').then((m) => m.ledgerRoutes),
  },
  {
    path: 'payables',
    data: { screenCode: 'capital.payables' },
    canActivate: [screenGuard],
    loadChildren: () => import('./payables/payables.routes').then((m) => m.payablesRoutes),
  },
];
