import { Component, computed, ElementRef, inject, input, signal, viewChild } from '@angular/core';
import { Router, RouterLink } from '@angular/router';

import { AuthService } from '~/services/auth.service';
import { PushService } from '~/services/push.service';
import { apiErrorMessage } from '~/shared/api-error';
import { HillPipe } from '~/shared/hill-pipe';
import { VI } from '~/shared/i18n/vi';
import { Icon, IconName } from '~/shared/icon/icon';
import { WORK_ICONS } from '~/shared/icon/work-icons';
import { InitialPipe } from '~/shared/initial-pipe';
import { MapStylePicker } from '~/shared/map-style/map-style';
import { PushToggle } from '~/shared/push-toggle/push-toggle';
import { shortDay } from '~/shared/vn-time';

import { DashboardService } from '../../dashboard.service';
import { Notice, TimelineWork } from '../../dashboard.type';
import { agoText } from '../../dashboard.view';

type Tab = 'notices' | 'history' | 'settings';

const TAB_ICONS: Record<Tab, IconName> = {
  notices: 'bell',
  history: 'history',
  settings: 'settings',
};

// Cụm 3 nút góc trên trang Tổng quan, bấm nút nào thì mở pop-up ở đúng mục đó
@Component({
  imports: [HillPipe, Icon, InitialPipe, MapStylePicker, PushToggle, RouterLink],
  selector: 'app-dashboard-top-menu',
  styleUrl: './top-menu.scss',
  templateUrl: './top-menu.html',
})
export class TopMenu {
  private readonly auth = inject(AuthService);
  private readonly router = inject(Router);
  private readonly dialog = viewChild.required<ElementRef<HTMLDialogElement>>('dialog');

  readonly notices = input.required<Notice[]>();

  protected readonly text = VI.overview.topMenu;
  protected readonly common = VI.common;
  protected readonly settingsText = VI.settings;
  protected readonly kinds = VI.farmLogs.kinds;
  protected readonly icons = WORK_ICONS;
  protected readonly tabIcons = TAB_ICONS;
  protected readonly user = this.auth.user;
  protected readonly push = inject(PushService);

  // Lịch sử lấy từ Nhật ký canh tác nên ai xem được nhật ký mới thấy
  protected readonly tabs = computed((): Tab[] =>
    this.auth.can('farm.farm-logs', 'view')
      ? ['notices', 'history', 'settings']
      : ['notices', 'settings'],
  );

  // undefined là pop-up đang đóng
  protected readonly tab = signal<Tab | undefined>(undefined);
  protected readonly historyView = signal<'recent' | 'timeline'>('recent');
  protected readonly logoutError = signal<string | undefined>(undefined);

  protected readonly history = inject(DashboardService).getHistory(() => this.tab() === 'history');
  private readonly historyData = computed(() =>
    this.history.hasValue() ? this.history.value() : undefined,
  );
  protected readonly historyError = computed(() => {
    const error = this.history.error();
    return error ? apiErrorMessage(error) : undefined;
  });
  protected readonly recent = computed(() => {
    const data = this.historyData();
    return data?.recent.map((work) => ({
      ...work,
      ago: agoText(work.doneOn, data.date),
      countText: this.text.count.replace('{count}', String(work.count30Days)),
    }));
  });
  // Mỗi ngày một nhóm, máy chủ đã xếp mới nhất đứng đầu
  protected readonly days = computed(() => {
    const data = this.historyData();
    const days = new Map<string, TimelineWork[]>();
    for (const work of data?.timeline ?? []) {
      days.set(work.doneOn, [...(days.get(work.doneOn) ?? []), work]);
    }
    return [...days].map(([date, works]) => ({
      date,
      name: `${shortDay(date)} · ${agoText(date, data?.date ?? date)}`,
      works,
    }));
  });

  protected open(tab: Tab): void {
    this.tab.set(tab);
    this.dialog().nativeElement.showModal();
  }

  protected close(): void {
    this.dialog().nativeElement.close();
  }

  // Bấm ra ngoài khung thì đóng, vì nền mờ thuộc về chính thẻ dialog
  protected closeOnBackdrop(event: Event): void {
    if (event.target === this.dialog().nativeElement) this.close();
  }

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
