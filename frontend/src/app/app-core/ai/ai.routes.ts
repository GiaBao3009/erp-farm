import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

export const aiRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: 'assistant' },
  {
    path: 'assistant',
    data: { screenCode: 'ai.assistant' },
    canActivate: [screenGuard],
    loadChildren: () => import('./assistant/assistant.routes').then((m) => m.assistantRoutes),
  },
];
