import { HttpClient, HttpErrorResponse } from '@angular/common/http';
import { inject, Service, signal } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import { Action, ScreenCode } from '~/shared/screen-code';

import { Me } from './auth.type';

const CACHE_KEY = 'me';

@Service()
export class AuthService {
  private readonly http = inject(HttpClient);
  private readonly current = signal<Me | null>(null);
  private isFresh = false;

  readonly user = this.current.asReadonly();

  // Chỉ để ẩn/hiện nút và menu. BE luôn kiểm tra lại quyền ở từng API.
  can(screen: ScreenCode, action: Action): boolean {
    return this.current()?.permissions[screen]?.[action] ?? false;
  }

  // Lấy người đang đăng nhập, chỉ gọi BE một lần. Mất mạng thì dùng bản lưu lần trước
  // để vẫn mở được app ngoài vườn.
  async load(): Promise<Me | null> {
    if (this.isFresh) return this.current();
    return this.refresh();
  }

  async refresh(): Promise<Me | null> {
    try {
      this.setUser(await firstValueFrom(this.http.get<Me>('/api/auth/me')));
    } catch (error) {
      if (error instanceof HttpErrorResponse && error.status === 401) this.clear();
      else this.current.set(readCache());
    }
    return this.current();
  }

  async login(phone: string, password: string): Promise<void> {
    this.setUser(await firstValueFrom(this.http.post<Me>('/api/auth/login', { phone, password })));
  }

  async logout(): Promise<void> {
    await firstValueFrom(this.http.post('/api/auth/logout', null));
    this.clear();
  }

  async changePassword(currentPassword: string, newPassword: string): Promise<void> {
    await firstValueFrom(
      this.http.post('/api/auth/change-password', { currentPassword, newPassword }),
    );
    await this.refresh();
  }

  clear(): void {
    this.isFresh = true;
    this.current.set(null);
    localStorage.removeItem(CACHE_KEY);
  }

  private setUser(user: Me): void {
    this.isFresh = true;
    this.current.set(user);
    localStorage.setItem(CACHE_KEY, JSON.stringify(user));
  }
}

function readCache(): Me | null {
  const cached = localStorage.getItem(CACHE_KEY);
  return cached ? (JSON.parse(cached) as Me) : null;
}
