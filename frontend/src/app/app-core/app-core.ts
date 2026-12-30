import { Component, computed, effect, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { PushService } from '~/services/push.service';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';
import { OpenIncidentsService } from '~/shared/open-incidents/open-incidents.service';

import { ASSISTANT_LINK, findArea, MENU, MORE_LINK } from './router';

@Component({
  imports: [Icon, RouterLink, RouterLinkActive, RouterOutlet],
  selector: 'app-core',
  styleUrl: './app-core.scss',
  templateUrl: './app-core.html',
})
export class AppCore {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);

  private readonly openIncidents = inject(OpenIncidentsService);

  protected readonly text = VI;
  protected readonly moreLink = MORE_LINK;
  protected readonly assistantLink = ASSISTANT_LINK;
  protected readonly incidentCount = this.openIncidents.count;
  protected readonly menu = computed(() =>
    MENU.filter((area) => area.modules.some(({ screenCode }) => this.auth.can(screenCode, 'view'))),
  );

  private readonly url = computed(() => {
    this.router.lastSuccessfulNavigation();
    return this.router.url;
  });
  // Mục menu đang mở
  protected readonly area = computed(() => findArea(this.url()));

  // Ai xem được Tổng quan thì Cài đặt là pop-up ở đó, không cần thêm lối vào
  protected readonly canSeeOverview = computed(() => this.auth.can('overview.dashboard', 'view'));
  protected readonly canAsk = computed(() => this.auth.can('ai.assistant', 'view'));

  // Điện thoại: nút Chấm công dưới đáy
  protected readonly labor = computed(() => this.menu().find(({ link }) => link === '/labor'));
  // Điện thoại: đang ở Đồi, Kho, Chi phí... thì nút đầu sáng, vì vào các mục đó từ Tổng quan
  protected readonly phoneSpot = computed(() => {
    if (this.url().split('?')[0] === ASSISTANT_LINK) return 'ask';
    return this.labor() && this.area() === this.labor() ? 'labor' : 'first';
  });

  // Các màn hình của mảng đang mở, chỉ hiện khi người dùng xem được từ 2 màn hình
  protected readonly tabs = computed(() => {
    const modules = this.area()?.modules.filter(
      ({ screenCode, mergedInto }) =>
        this.auth.can(screenCode, 'view') && !(mergedInto && this.auth.can(mergedInto, 'view')),
    );
    return modules && modules.length > 1 ? modules : [];
  });

  constructor() {
    void inject(PushService).check();
    // Mở lại Đồi canh tác thì đếm lại sự cố chưa xử lý
    effect(() => {
      const isAtFarm = this.area()?.link === '/farm';
      this.openIncidents.watch(isAtFarm && this.auth.can('incidents.reports', 'view'));
    });
  }
}
