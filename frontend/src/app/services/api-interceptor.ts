import { HttpErrorResponse, HttpInterceptorFn } from '@angular/common/http';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';

import { SCREEN_HEADER } from '~/shared/screen-code';

import { AuthService } from './auth.service';

// Gắn mã màn hình đang mở vào mọi request tới BE, và về trang đăng nhập khi phiên hết hạn.
// Trang gom dữ liệu của nhiều mục (Chấm công, Tiền công) thì service tự ghi mã, xem `asScreen`.
export const apiInterceptor: HttpInterceptorFn = (request, next) => {
  if (!request.url.startsWith('/api/')) return next(request);

  // Bước 1: Gắn x-screen-code lấy từ route
  const router = inject(Router);
  const auth = inject(AuthService);
  const screenCode = currentScreenCode(router);
  const withScreen =
    screenCode && !request.headers.has(SCREEN_HEADER)
      ? request.clone({ setHeaders: { [SCREEN_HEADER]: screenCode } })
      : request;

  // Bước 2: Hết phiên thì đăng nhập lại. API đăng nhập tự xử lý lỗi 401 của nó
  return next(withScreen).pipe(
    catchError((error: HttpErrorResponse) => {
      if (error.status === 401 && !request.url.startsWith('/api/auth/')) {
        auth.clear();
        void router.navigateByUrl('/login');
      }
      return throwError(() => error);
    }),
  );
};

function currentScreenCode(router: Router): string | undefined {
  let route = router.routerState.snapshot.root;
  while (route.firstChild) route = route.firstChild;
  return route.data['screenCode'] as string | undefined;
}
