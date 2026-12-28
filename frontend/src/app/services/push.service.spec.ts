import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';
import { SwPush } from '@angular/service-worker';
import { BehaviorSubject } from 'rxjs';

import { AuthService } from './auth.service';
import { TEST_USER } from './auth.testing';
import { PushService } from './push.service';

const VIEW = { view: true, create: false, update: false, delete: false };
const USER = { ...TEST_USER, permissions: { 'incidents.reports': VIEW } };
const SUBSCRIPTION = { toJSON: () => ({ endpoint: 'may-nay' }) } as unknown as PushSubscription;

describe('PushService', () => {
  const subscription = new BehaviorSubject<PushSubscription | null>(null);
  const swPush = {
    isEnabled: true,
    subscription,
    requestSubscription: vi.fn(async () => {
      subscription.next(SUBSCRIPTION);
      return SUBSCRIPTION;
    }),
    unsubscribe: vi.fn(async () => subscription.next(null)),
  };
  let push: PushService;
  let http: HttpTestingController;

  async function setUp(permission: NotificationPermission, user: object = USER): Promise<void> {
    vi.stubGlobal('Notification', { permission });
    vi.stubGlobal('PushManager', class {});
    TestBed.configureTestingModule({
      providers: [
        provideHttpClient(),
        provideHttpClientTesting(),
        { provide: SwPush, useValue: swPush },
      ],
    });
    http = TestBed.inject(HttpTestingController);
    const loading = TestBed.inject(AuthService).load();
    http.expectOne('/api/auth/me').flush(user);
    await loading;
    push = TestBed.inject(PushService);
  }

  // Chờ request được gửi rồi trả lời
  async function reply(method: string, body: object | null): Promise<unknown> {
    const request = await vi.waitFor(() => http.expectOne({ method, url: '/api/push' }));
    request.flush(body);
    return request.request.body;
  }

  beforeEach(() => {
    localStorage.clear();
    subscription.next(null);
    vi.clearAllMocks();
  });
  afterEach(() => {
    http.verify();
    vi.unstubAllGlobals();
  });

  it('bật thì gửi địa chỉ máy này lên máy chủ, tắt thì gỡ', async () => {
    await setUp('default');
    await push.check();
    expect(push.state()).toBe('off');

    const enabling = push.setEnabled(true);
    await reply('GET', { publicKey: 'khoa', isEnabled: false });
    expect(await reply('PUT', null)).toEqual({ endpoint: 'may-nay' });
    await enabling;
    expect(swPush.requestSubscription).toHaveBeenCalledWith({ serverPublicKey: 'khoa' });
    expect(push.state()).toBe('on');

    const disabling = push.setEnabled(false);
    await reply('DELETE', null);
    await disabling;
    expect(push.state()).toBe('off');
    expect(swPush.unsubscribe).toHaveBeenCalled();
  });

  it('đăng nhập lại đúng người đã bật thì tự bật tiếp', async () => {
    localStorage.setItem('push-owner', USER.id);
    subscription.next(SUBSCRIPTION);
    await setUp('granted');

    const checking = push.check();
    await reply('GET', { publicKey: 'khoa', isEnabled: false });
    await reply('PUT', null);
    await checking;
    expect(push.state()).toBe('on');
  });

  it('người khác đăng nhập trên máy đó thì không tự bật', async () => {
    localStorage.setItem('push-owner', 'nguoi-khac');
    subscription.next(SUBSCRIPTION);
    await setUp('granted');

    const checking = push.check();
    await reply('GET', { publicKey: 'khoa', isEnabled: false });
    await checking;
    expect(push.state()).toBe('off');
  });

  it('máy đã chặn thông báo thì chỉ cách mở', async () => {
    await setUp('denied');
    await push.check();
    expect(push.state()).toBe('blocked');
  });

  it('không xem được sự cố thì không có phần này', async () => {
    await setUp('default', TEST_USER);
    await push.check();
    expect(push.isAllowed()).toBe(false);
    expect(push.state()).toBeUndefined();
  });
});
