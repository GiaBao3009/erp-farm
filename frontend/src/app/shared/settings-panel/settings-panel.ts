import { Component, computed, inject, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';

import { VI } from '../i18n/vi';
import { Icon } from '../icon/icon';
import { InitialPipe } from '../initial-pipe';
import { MapStylePicker } from '../map-style/map-style';
import { PushState } from '../push-toggle/push-state';
import { PushToggle } from '../push-toggle/push-toggle';
import { TextSizePicker } from '../text-size/text-size';
import { HealthService } from './health.service';
import { SettingsLink } from './settings-links';

export interface SettingsUser {
  fullName: string;
  phone: string;
}

export interface PushView {
  state: PushState | undefined;
  isSaving: boolean;
  error: string | undefined;
}

// Mọi cài đặt của app. Nằm trong pop-up ở Tổng quan; ai không xem được Tổng quan thì mở thành trang
@Component({
  imports: [Icon, InitialPipe, MapStylePicker, PushToggle, RouterLink, TextSizePicker],
  selector: 'app-settings-panel',
  styleUrl: './settings-panel.scss',
  templateUrl: './settings-panel.html',
})
export class SettingsPanel {
  readonly user = input.required<SettingsUser | null>();
  readonly links = input.required<readonly SettingsLink[]>();
  // Trống là không có quyền xem Sự cố nên không có mục báo sự cố
  readonly push = input.required<PushView | undefined>();
  // Ai xem được Tổng quan mới có bản đồ vườn
  readonly canSeeMap = input.required<boolean>();
  readonly logoutError = input<string>();

  readonly pushChanged = output<boolean>();
  readonly loggedOut = output<void>();

  protected readonly text = VI.settings;
  protected readonly health = inject(HealthService).getHealth();
  protected readonly serverStatus = computed(() => {
    if (this.health.isLoading()) return this.text.server.checking;
    return this.health.error() ? this.text.server.disconnected : this.text.server.connected;
  });
}
