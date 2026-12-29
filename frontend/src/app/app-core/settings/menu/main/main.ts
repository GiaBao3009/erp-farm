import { Component, computed, inject } from '@angular/core';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { PushService } from '~/services/push.service';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';
import { InitialPipe } from '~/shared/initial-pipe';
import { MapStylePicker } from '~/shared/map-style/map-style';
import { PushToggle } from '~/shared/push-toggle/push-toggle';
import { ScreenCode } from '~/shared/screen-code';

import { MenuService } from '../menu.service';

interface ManagementLink {
  icon: IconName;
  screenCode: ScreenCode;
  link: string;
  title: string;
}

const MANAGEMENT_LINKS: readonly ManagementLink[] = [
  {
    icon: 'labor',
    screenCode: 'settings.users',
    link: '/settings/users',
    title: VI.users.title,
  },
  {
    icon: 'settings',
    screenCode: 'settings.permission-groups',
    link: '/settings/permission-groups',
    title: VI.permissionGroups.title,
  },
  {
    icon: 'ai',
    screenCode: 'settings.ai-models',
    link: '/settings/ai-models',
    title: VI.aiModels.title,
  },
];

@Component({
  imports: [Icon, InitialPipe, MapStylePicker, PushToggle, RouterLink],
  selector: 'app-menu-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  protected readonly text = VI.settings;
  protected readonly user = this.auth.user;
  protected readonly push = inject(PushService);
  protected readonly health = inject(MenuService).getHealth();

  protected readonly canSeeMap = computed(() => this.auth.can('overview.dashboard', 'view'));
  protected readonly managementLinks = computed(() =>
    MANAGEMENT_LINKS.filter(({ screenCode }) => this.auth.can(screenCode, 'view')),
  );

  protected readonly serverStatus = computed(() => {
    if (this.health.isLoading()) return this.text.server.checking;
    return this.health.error() ? this.text.server.disconnected : this.text.server.connected;
  });

  protected async logout(): Promise<void> {
    try {
      await this.auth.logout();
      await this.router.navigateByUrl('/login');
    } catch {
      // Mất mạng thì chưa đăng xuất được, khối kết nối bên dưới sẽ báo
      this.health.reload();
    }
  }
}
