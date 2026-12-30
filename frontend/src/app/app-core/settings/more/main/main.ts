import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';

import { MENU, SETTINGS_LINK } from '../../../router';

interface MoreItem {
  icon: IconName;
  title: string;
  note: string;
  link: string;
}

// Màu ô biểu tượng, để liếc là nhận ra mục
const TONES: Partial<Record<IconName, string>> = {
  finance: 'warning',
  capital: 'success',
  camera: 'info',
  weather: 'info',
  settings: 'neutral',
};

// Trang Thêm trên điện thoại, cho người không xem được Tổng quan: các mục không có nút dưới đáy
@Component({
  imports: [Icon, RouterLink],
  selector: 'app-more-main',
  styleUrl: './main.scss',
  templateUrl: './main.html',
})
export class Main {
  private readonly auth = inject(AuthService);

  protected readonly text = VI.more;
  protected readonly tones = TONES;

  protected readonly items = computed((): MoreItem[] => {
    // Bước 1: Các mảng của menu không có nút dưới đáy, chỉ lấy mảng được xem
    const areas = MENU.flatMap(({ icon, title, note, link, modules }) =>
      note && modules.some(({ screenCode }) => this.auth.can(screenCode, 'view'))
        ? { icon, title, note, link }
        : [],
    );

    // Bước 2: Thêm Thời tiết và Cài đặt, hai mục không nằm trong menu
    const weather: MoreItem[] = this.auth.can('weather.forecast', 'view')
      ? [
          {
            icon: 'weather',
            title: VI.weather.title,
            note: this.text.weather,
            link: '/weather/forecast/main',
          },
        ]
      : [];
    const settings: MoreItem = {
      icon: 'settings',
      title: VI.nav.settings,
      note: this.text.settings,
      link: SETTINGS_LINK,
    };
    return [...areas, ...weather, settings];
  });
}
