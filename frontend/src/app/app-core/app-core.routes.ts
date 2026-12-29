import { Routes } from '@angular/router';

import { VI } from '~/shared/i18n/vi';

import { redirectToHome } from './router';

export const appCoreRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToHome },
  {
    path: 'overview',
    title: `${VI.overview.title} | ${VI.appName}`,
    loadChildren: () => import('./overview/overview.routes').then((m) => m.overviewRoutes),
  },
  {
    path: 'farm',
    title: `${VI.farm.title} | ${VI.appName}`,
    loadChildren: () => import('./farm/farm.routes').then((m) => m.farmRoutes),
  },
  {
    path: 'weather',
    title: `${VI.weather.title} | ${VI.appName}`,
    loadChildren: () => import('./weather/weather.routes').then((m) => m.weatherRoutes),
  },
  {
    path: 'warehouse',
    title: `${VI.warehouse.title} | ${VI.appName}`,
    loadChildren: () => import('./warehouse/warehouse.routes').then((m) => m.warehouseRoutes),
  },
  {
    path: 'labor',
    title: `${VI.nav.labor} | ${VI.appName}`,
    loadChildren: () => import('./labor/labor.routes').then((m) => m.laborRoutes),
  },
  {
    path: 'capital',
    title: `${VI.nav.capital} | ${VI.appName}`,
    loadChildren: () => import('./capital/capital.routes').then((m) => m.capitalRoutes),
  },
  {
    path: 'finance',
    title: `${VI.nav.finance} | ${VI.appName}`,
    loadChildren: () => import('./finance/finance.routes').then((m) => m.financeRoutes),
  },
  {
    path: 'pests',
    title: `${VI.pests.title} | ${VI.appName}`,
    loadChildren: () => import('./pests/pests.routes').then((m) => m.pestsRoutes),
  },
  {
    path: 'incidents',
    title: `${VI.incidents.title} | ${VI.appName}`,
    loadChildren: () => import('./incidents/incidents.routes').then((m) => m.incidentsRoutes),
  },
  {
    path: 'ai',
    title: `${VI.assistant.title} | ${VI.appName}`,
    loadChildren: () => import('./ai/ai.routes').then((m) => m.aiRoutes),
  },
  {
    path: 'settings',
    title: `${VI.settings.title} | ${VI.appName}`,
    loadChildren: () => import('./settings/settings.routes').then((m) => m.settingsRoutes),
  },
  { path: '**', redirectTo: redirectToHome },
];
