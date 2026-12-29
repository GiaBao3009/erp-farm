import { Component, computed, inject } from '@angular/core';
import { Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { PushService } from '~/services/push.service';
import { VI } from '~/shared/i18n/vi';
import { Icon } from '~/shared/icon/icon';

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

  protected readonly text = VI;
  protected readonly moreLink = MORE_LINK;
  protected readonly assistantLink = ASSISTANT_LINK;
  protected readonly menu = computed(() =>
    MENU.filter((area) => area.modules.some(({ screenCode }) => this.auth.can(screenCode, 'view'))),
  );

  // Mục menu đang mở
  protected readonly area = computed(() => {
    this.router.lastSuccessfulNavigation();
    return findArea(this.router.url);
  });

  // Điện thoại: đang ở mục không có nút dưới đáy thì nút Thêm sáng
  protected readonly isInMore = computed(() => !this.area()?.isOnPhone);

  // Nút Nói AI. Điện thoại: chỉ nổi ở trang xem, không che nút Lưu của form
  protected readonly canAsk = computed(() => this.auth.can('ai.assistant', 'view'));
  protected readonly isAskFloating = computed(() => {
    this.router.lastSuccessfulNavigation();
    const [path] = this.router.url.split('?');
    return path !== ASSISTANT_LINK && /\/(main|get-list)$/.test(path);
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
  }
}
