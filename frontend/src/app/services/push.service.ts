import { HttpClient } from '@angular/common/http';
import { computed, inject, Service, signal } from '@angular/core';
import { SwPush } from '@angular/service-worker';
import { firstValueFrom } from 'rxjs';

import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { PushState } from '~/shared/push-toggle/push-state';

import { AuthService } from './auth.service';

interface PushStatus {
  publicKey: string;
  isEnabled: boolean;
}

// Ai đã bật trên máy này. Đăng nhập lại đúng người đó thì tự bật tiếp
const OWNER_KEY = 'push-owner';

// Báo sự cố về điện thoại đang dùng, kể cả khi app đang đóng.
@Service()
export class PushService {
  private readonly http = inject(HttpClient);
  private readonly auth = inject(AuthService);
  // Không có khi chạy test
  private readonly push = inject(SwPush, { optional: true });

  private readonly currentState = signal<PushState | undefined>(undefined);
  private readonly saving = signal(false);
  private readonly lastError = signal<string | undefined>(undefined);

  readonly state = this.currentState.asReadonly();
  readonly isSaving = this.saving.asReadonly();
  readonly error = this.lastError.asReadonly();
  // Trống là không có quyền xem Sự cố
  readonly view = computed(() =>
    this.isAllowed()
      ? { state: this.state(), isSaving: this.isSaving(), error: this.error() }
      : undefined,
  );
  readonly isAllowed = computed(() => this.auth.can('incidents.reports', 'view'));

  // Gọi mỗi lần vào app: xem máy này đã bật chưa
  async check(): Promise<void> {
    this.lastError.set(undefined);
    if (!this.isAllowed()) return;

    // Bước 1: Máy có nhận được tin không
    const push = this.push;
    if (!push?.isEnabled || !('Notification' in window) || !('PushManager' in window)) {
      this.currentState.set('unsupported');
      return;
    }
    if (Notification.permission === 'denied') {
      this.currentState.set('blocked');
      return;
    }

    // Bước 2: So với máy chủ. Phiên cũ đã hết mà vẫn người đó đăng nhập lại thì bật tiếp
    const subscription = await firstValueFrom(push.subscription);
    if (!subscription) {
      this.currentState.set('off');
      return;
    }
    const isOwner = localStorage.getItem(OWNER_KEY) === this.auth.user()?.id;
    try {
      const { isEnabled } = await this.getStatus();
      if (!isEnabled && isOwner) await this.save(subscription);
      this.currentState.set(isEnabled || isOwner ? 'on' : 'off');
    } catch {
      // Mất mạng thì theo lần bật trước trên máy này
      this.currentState.set(isOwner ? 'on' : 'off');
    }
  }

  async setEnabled(isEnabled: boolean): Promise<void> {
    if (this.saving() || !this.push) return;
    this.saving.set(true);
    this.lastError.set(undefined);
    try {
      if (isEnabled) await this.enable(this.push);
      else await this.disable(this.push);
    } catch (error) {
      if (Notification.permission === 'denied') this.currentState.set('blocked');
      else if (error instanceof DOMException) this.lastError.set(VI.push.failed);
      else this.lastError.set(apiErrorMessage(error));
    } finally {
      this.saving.set(false);
    }
  }

  private async enable(push: SwPush): Promise<void> {
    const { publicKey } = await this.getStatus();
    // Bỏ đăng ký cũ, vì trình duyệt không cho đăng ký lại bằng khóa khác
    if (await firstValueFrom(push.subscription)) await push.unsubscribe();
    await this.save(await push.requestSubscription({ serverPublicKey: publicKey }));
    localStorage.setItem(OWNER_KEY, this.auth.user()?.id ?? '');
    this.currentState.set('on');
  }

  private async disable(push: SwPush): Promise<void> {
    await firstValueFrom(this.http.delete('/api/push'));
    localStorage.removeItem(OWNER_KEY);
    this.currentState.set('off');
    if (await firstValueFrom(push.subscription)) await push.unsubscribe();
  }

  private getStatus(): Promise<PushStatus> {
    return firstValueFrom(this.http.get<PushStatus>('/api/push'));
  }

  private save(subscription: PushSubscription): Promise<unknown> {
    return firstValueFrom(this.http.put('/api/push', subscription.toJSON()));
  }
}
