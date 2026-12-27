import { HttpErrorResponse } from '@angular/common/http';

import { apiErrorMessage } from './api-error';
import { VI } from './i18n/vi';

describe('apiErrorMessage', () => {
  it('dùng câu báo lỗi của BE', () => {
    const error = new HttpErrorResponse({ status: 409, error: { message: 'Đã có đồi tên này' } });
    expect(apiErrorMessage(error)).toBe('Đã có đồi tên này');
  });

  it('mất mạng thì báo tiếng Việt, không hiện lỗi của trình duyệt', () => {
    const error = new HttpErrorResponse({ status: 0, error: new TypeError('Failed to fetch') });
    expect(apiErrorMessage(error)).toBe(VI.common.networkError);
  });
});
