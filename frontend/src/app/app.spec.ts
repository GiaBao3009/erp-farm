import { provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { provideRouter, Router } from '@angular/router';

import { App } from './app';
import { routes } from './app.routes';
import { apiInterceptor } from './services/api-interceptor';
import { TEST_USER } from './services/auth.testing';

describe('App', () => {
  // Mở url với kết quả của /api/auth/me cho trước, trả về url cuối cùng
  async function open(url: string, respond: (http: HttpTestingController) => void) {
    localStorage.clear();
    TestBed.configureTestingModule({
      providers: [
        provideRouter(routes),
        provideHttpClient(withInterceptors([apiInterceptor])),
        provideHttpClientTesting(),
      ],
    });
    const fixture = TestBed.createComponent(App);
    const router = TestBed.inject(Router);
    const navigation = router.navigateByUrl(url);
    // Lần đầu còn phải nạp mã của trang, máy bận thì lâu hơn 1 giây mặc định
    await vi.waitFor(() => respond(TestBed.inject(HttpTestingController)), { timeout: 10_000 });
    await navigation;
    // Không chờ whenStable: màn Cài đặt còn gọi /api/health
    fixture.detectChanges();
    return { url: router.url, element: fixture.nativeElement as HTMLElement };
  }

  it('chưa đăng nhập thì về trang đăng nhập', async () => {
    const { url } = await open('/farm/plots/get-list', (http) =>
      http.expectOne('/api/auth/me').flush(null, { status: 401, statusText: 'Unauthorized' }),
    );

    expect(url).toBe('/login');
  });

  it('mở app thì vào module đầu tiên được xem, menu chỉ hiện mảng có quyền', async () => {
    const { url, element } = await open('/', (http) =>
      http.expectOne('/api/auth/me').flush(TEST_USER),
    );

    expect(url).toBe('/farm/plots/get-list');
    // Máy tính: Đồi canh tác, Cài đặt nằm ngoài menu. Điện thoại: nút Thêm
    const names = [...element.querySelectorAll('.menu a, .settings-link, .phone-menu a')];
    expect(names.map((link) => link.textContent?.trim())).toEqual([
      'Đồi canh tác',
      'Cài đặt',
      'Thêm',
    ]);
  });

  it('mở thẳng URL không có quyền thì bị chuyển đi', async () => {
    const { url } = await open('/settings/users/get-list', (http) =>
      http.expectOne('/api/auth/me').flush(TEST_USER),
    );

    expect(url).toBe('/settings/menu/main');
  });

  it('đang dùng mật khẩu tạm thì phải đổi trước', async () => {
    const { url } = await open('/farm', (http) =>
      http.expectOne('/api/auth/me').flush({ ...TEST_USER, mustChangePassword: true }),
    );

    expect(url).toBe('/change-password');
  });
});
