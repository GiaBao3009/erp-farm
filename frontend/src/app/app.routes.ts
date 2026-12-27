import { Routes } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { authGuard, loggedInGuard } from './services/auth-guard';

export const routes: Routes = [
  {
    path: 'login',
    title: `${VI.login.title} | ${VI.appName}`,
    loadComponent: () => import('./app-login/login/login').then((m) => m.Login),
  },
  {
    path: 'change-password',
    title: `${VI.changePassword.title} | ${VI.appName}`,
    canActivate: [loggedInGuard],
    loadComponent: () =>
      import('./app-login/change-password/change-password').then((m) => m.ChangePassword),
  },
  {
    path: '',
    canActivate: [authGuard],
    loadComponent: () => import('./app-core/app-core').then((m) => m.AppCore),
    loadChildren: () => import('./app-core/app-core.routes').then((m) => m.appCoreRoutes),
  },
];
