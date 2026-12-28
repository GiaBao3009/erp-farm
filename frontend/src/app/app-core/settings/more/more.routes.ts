import { Routes } from '@angular/router';

export const moreRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'main' },
  { path: 'main', loadComponent: () => import('./main/main').then((m) => m.Main) },
];
