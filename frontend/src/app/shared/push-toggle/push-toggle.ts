import { Component, computed, input, output } from '@angular/core';

import { VI } from '../i18n/vi';
import { Icon } from '../icon/icon';
import { PushState } from './push-state';

// Dòng bật, tắt báo sự cố về điện thoại đang dùng
@Component({
  imports: [Icon],
  selector: 'app-push-toggle',
  styleUrl: './push-toggle.scss',
  templateUrl: './push-toggle.html',
})
export class PushToggle {
  // undefined là đang kiểm tra
  readonly state = input.required<PushState | undefined>();
  readonly isSaving = input(false);
  readonly error = input<string>();
  readonly changed = output<boolean>();

  protected readonly text = VI.push;
  protected readonly note = computed(() => this.text.notes[this.state() ?? 'checking']);
  protected readonly canSwitch = computed(() => ['on', 'off'].includes(this.state() ?? ''));
}
