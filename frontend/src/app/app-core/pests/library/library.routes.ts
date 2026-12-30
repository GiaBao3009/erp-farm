import { Routes } from '@angular/router';

export const libraryRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'get-list' },
  { path: 'get-list', loadComponent: () => import('./get-list/get-list').then((m) => m.GetList) },
  { path: 'view/:id', loadComponent: () => import('./view/view').then((m) => m.View) },
];
