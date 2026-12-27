import { HttpErrorResponse } from '@angular/common/http';

import { VI } from './i18n/vi';

// Lấy câu báo lỗi tiếng Việt BE trả về. Mất mạng hoặc server hỏng thì dùng câu chung.
export function apiErrorMessage(error: unknown): string {
  // status 0 là không tới được server: error.error lúc này là lỗi tiếng Anh của trình duyệt
  const isFromServer = error instanceof HttpErrorResponse && error.status !== 0;
  if (isFromServer && typeof error.error?.message === 'string') {
    return error.error.message;
  }
  return VI.common.networkError;
}
