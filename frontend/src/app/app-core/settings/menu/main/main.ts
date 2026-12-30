import { Component, computed, inject, signal } from '@angular/core';
import { Router } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { PushService } from '~/services/push.service';
import { apiErrorMessage } from '~/shared/api-error';
import { VI } from '~/shared/i18n/vi';
import { SETTINGS_LINKS } from '~/shared/settings-panel/settings-links';
import { SettingsPanel } from '~/shared/settings-panel/settings-panel';

// Trang Cài đặt của người không xem được Tổng quan. Người khác dùng pop-up ở Tổng quan
@Component({
  imports: [SettingsPanel],
  selector: 'app-menu-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  protected readonly pushService = inject(PushService);

  protected readonly text = VI.settings;
  protected readonly user = this.auth.user;
  protected readonly push = this.pushService.view;
  protected readonly links = computed(() =>
    SETTINGS_LINKS.filter(({ screenCode }) => this.auth.can(screenCode, 'view')),
  );
  protected readonly logoutError = signal<string | undefined>(undefined);

  protected async logout(): Promise<void> {
    this.logoutError.set(undefined);
    try {
      await this.auth.logout();
      await this.router.navigateByUrl('/login');
    } catch (error) {
      this.logoutError.set(apiErrorMessage(error));
    }
  }
}
