import { Routes } from '@angular/router';

export const aiModelsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'main' },
  { path: 'main', loadComponent: () => import('./main/main').then((m) => m.Main) },
];
