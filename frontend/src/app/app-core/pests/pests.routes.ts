import { Routes } from '@angular/router';

import { screenGuard } from '~/services/auth-guard';

import { redirectToArea } from '../router';

export const pestsRoutes: Routes = [
  { path: '', pathMatch: 'full', redirectTo: redirectToArea('/pests') },
  {
    path: 'diagnoses',
    data: { screenCode: 'pests.diagnoses' },
    canActivate: [screenGuard],
    loadChildren: () => import('./diagnoses/diagnoses.routes').then((m) => m.diagnosesRoutes),
  },
  {
    // Thư viện ảnh mẫu, chỉ để xem nên dùng chung quyền Xem của Sâu bệnh
    path: 'library',
    data: { screenCode: 'pests.diagnoses' },
    canActivate: [screenGuard],
    loadChildren: () => import('./library/library.routes').then((m) => m.libraryRoutes),
  },
];
