import { Component, input } from '@angular/core';

import { Icon, IconName } from '../icon/icon';

@Component({
  imports: [Icon],
  selector: 'app-empty-state',
  styleUrl: './empty-state.scss',
  templateUrl: './empty-state.html',
})
export class EmptyState {
  readonly icon = input.required<IconName>();
  readonly title = input.required<string>();
  readonly description = input.required<string>();
}
