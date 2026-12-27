import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { AuthService } from './auth.service';
import { TEST_USER } from './auth.testing';

describe('AuthService', () => {
  let auth: AuthService;
  let http: HttpTestingController;

  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    auth = TestBed.inject(AuthService);
    http = TestBed.inject(HttpTestingController);
  });

  it('chỉ cho phép đúng quyền được cấp', async () => {
    const loading = auth.load();
    http.expectOne('/api/auth/me').flush(TEST_USER);
    await loading;

    expect(auth.can('farm.plots', 'create')).toBe(true);
    expect(auth.can('farm.plots', 'delete')).toBe(false);
    expect(auth.can('finance.expenses', 'view')).toBe(false);
  });

  it('mất mạng thì dùng thông tin lưu lần trước, hết phiên thì xóa', async () => {
    localStorage.setItem('me', JSON.stringify(TEST_USER));

    const offline = auth.load();
    http.expectOne('/api/auth/me').error(new ProgressEvent('error'));
    expect((await offline)?.fullName).toBe(TEST_USER.fullName);

    const expired = auth.load();
    http.expectOne('/api/auth/me').flush(null, { status: 401, statusText: 'Unauthorized' });
    expect(await expired).toBeNull();
    expect(localStorage.getItem('me')).toBeNull();
  });
});
