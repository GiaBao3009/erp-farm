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
  alert: 'danger',
  camera: 'info',
  weather: 'info',
  settings: 'neutral',
};

// Trang Thêm trên điện thoại: các mục không có nút dưới đáy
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
    // Bước 1: Các mảng của menu mà điện thoại không hiện sẵn, chỉ lấy mảng được xem
    const areas = MENU.filter(
      ({ isOnPhone, modules }) =>
        !isOnPhone && modules.some(({ screenCode }) => this.auth.can(screenCode, 'view')),
    ).map(({ icon, title, note = '', link }) => ({ icon, title, note, link }));

    // Bước 2: Cẩm nang nằm trong Đồi canh tác, đặt thêm lối vào ở đây cho dễ thấy
    const guides: MoreItem[] = this.auth.can('farm.guides', 'view')
      ? [
          {
            icon: 'guide',
            title: VI.guides.title,
            note: this.text.guides,
            link: '/farm/guides/get-list',
          },
        ]
      : [];

    // Bước 3: Thêm Thời tiết và Cài đặt, hai mục không nằm trong menu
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
    return [...guides, ...areas, ...weather, settings];
  });
}
