import { Routes } from '@angular/router';

export const libraryRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  { path: 'view/:id', loadComponent: () => import('./view/view').then((m) => m.View) },
  {
    path: 'prevention',
    loadComponent: () => import('./prevention/prevention').then((m) => m.Prevention),
  },
  { path: 'care', loadComponent: () => import('./care/care').then((m) => m.Care) },
];
