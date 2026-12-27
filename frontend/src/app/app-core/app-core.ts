import { Component, computed, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

import { MENU } from './router';

@Component({
  imports: [Icon, RouterLink, RouterLinkActive, RouterOutlet],
  selector: 'app-core',
  styleUrl: './app-core.scss',
  templateUrl: './app-core.html',
})
export class AppCore {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  protected readonly text = VI;
  protected readonly menu = computed(() =>
    MENU.filter((area) => area.modules.some(({ screenCode }) => this.auth.can(screenCode, 'view'))),
  );

  // Các màn hình của mảng đang mở, chỉ hiện khi người dùng xem được từ 2 màn hình
  protected readonly tabs = computed(() => {
    this.router.lastSuccessfulNavigation();
    const area = MENU.find(({ link }) => this.router.url.startsWith(`${link}/`));
    const modules = area?.modules.filter(({ screenCode }) => this.auth.can(screenCode, 'view'));
    return modules && modules.length > 1 ? modules : [];
  });
}
